use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::IpAddr;
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

const TOPICS: [&str; 4] = ["bug", "access", "sponsor", "question"];
const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
const WINDOW_SECONDS: u64 = 10 * 60;
const TICKETS_PER_VISITOR: usize = 5;
const TICKETS_OVERALL: usize = 200;
const INVISIBLE: [std::ops::RangeInclusive<char>; 5] = ['\u{200B}'..='\u{200F}', '\u{2028}'..='\u{202E}', '\u{2060}'..='\u{206F}', '\u{FEFF}'..='\u{FEFF}', '\u{FFF9}'..='\u{FFFB}'];

static RECENT: Mutex<Vec<(u64, String)>> = Mutex::new(Vec::new());
static STORE: Mutex<()> = Mutex::new(());

pub fn post() -> Response {
    if !body!("website").trim().is_empty() {
        return Response::see_other("/support/sent");
    }
    let name = body!("name").trim().to_string();
    let email = body!("email").trim().to_string();
    let topic = body!("topic").trim().to_string();
    let version = body!("version").trim().to_string();
    let details = body!("details").replace("\r\n", "\n").trim().to_string();
    if !valid(&name, &email, &topic, &version, &details) {
        return Response::see_other("/support/problem");
    }
    let received = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    if !admitted(&client!(), received) {
        eprintln!("support ticket refused: too many in the last {} minutes", WINDOW_SECONDS / 60);
        return Response::see_other("/support/problem");
    }
    let line = json!({ "received": received, "topic": topic, "name": name, "email": email, "version": version, "details": details }).to_string() + "\n";
    let path = std::env::var("OTTTTER_TICKETS").unwrap_or_else(|_| "tickets.jsonl".to_string());
    if let Err(error) = store(&path, &line) {
        eprintln!("support ticket not stored in {path}: {error}");
        return Response::see_other("/support/problem");
    }
    Response::see_other("/support/sent")
}

fn admitted(visitor: &str, now: u64) -> bool {
    let mut recent = RECENT.lock().unwrap_or_else(PoisonError::into_inner);
    recent.retain(|(at, _)| now.saturating_sub(*at) < WINDOW_SECONDS);
    let counted = visitor.parse::<IpAddr>().is_ok_and(|address| !address.is_loopback());
    let theirs = recent.iter().filter(|(_, from)| from == visitor).count();
    if recent.len() >= TICKETS_OVERALL || (counted && theirs >= TICKETS_PER_VISITOR) {
        return false;
    }
    recent.push((now, visitor.to_string()));
    true
}

fn store(path: &str, line: &str) -> io::Result<()> {
    let _writing = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    let held = fs::metadata(path).map_or(0, |file| file.len());
    if held.saturating_add(line.len() as u64) > MAX_FILE_BYTES {
        return Err(io::Error::other("the file is full: move it away to accept tickets again"));
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(line.as_bytes())
}

fn valid(name: &str, email: &str, topic: &str, version: &str, details: &str) -> bool {
    let length = |text: &str, range: std::ops::RangeInclusive<usize>| range.contains(&text.chars().count());
    let clean = |text: &str| !text.chars().any(|c| (c.is_control() && c != '\n' && c != '\t') || INVISIBLE.iter().any(|range| range.contains(&c)));
    length(name, 1..=80)
        && length(email, 3..=120)
        && address(email)
        && TOPICS.contains(&topic)
        && length(version, 0..=40)
        && length(details, 10..=4000)
        && [name, email, topic, version, details].into_iter().all(clean)
}

fn address(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else { return false };
    let local_ok = !local.is_empty() && local.chars().all(|c| c.is_alphanumeric() || "._%+-".contains(c));
    let label_ok = |label: &str| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-') && label.chars().all(|c| c.is_alphanumeric() || c == '-');
    local_ok && domain.contains('.') && domain.split('.').all(label_ok)
}
