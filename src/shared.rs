pub const FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-300";
pub const SPONSOR: &str = "https://github.com/sponsors/iplustsolution";
pub const DOCS_VERSION: &str = "0.0.1";
pub const PAD: &str = "px-5 sm:px-8 lg:px-12 2xl:px-20 min-[2200px]:px-32";
pub const CREAM: &str = "bg-gradient-to-br from-[#fff7ec] via-[#ffe8cf] to-[#ffcf9e] text-stone-900";
pub const GLASS: &str = "border border-stone-900/10 bg-white/70 backdrop-blur-xl dark:border-white/10 dark:bg-white/[0.035]";
pub const H1: &str = "max-w-[18ch] text-[clamp(2.6rem,5.5vw,6rem)] font-semibold leading-[1] tracking-[-0.04em] text-stone-950 dark:text-white";
const H2: &str = "max-w-[22ch] text-[clamp(2.1rem,4.2vw,4.75rem)] font-semibold leading-[1.02] tracking-[-0.035em] text-stone-950 dark:text-white";

const BRAND: &str = "OTTTTER";
const GRADIENT: &str = "bg-gradient-to-r from-orange-600 via-amber-500 to-orange-600 bg-clip-text text-transparent dark:from-orange-400 dark:via-amber-300 dark:to-orange-500";
const LINK: &str = "rounded font-medium text-orange-700 underline decoration-orange-400/40 underline-offset-4 transition hover:text-orange-900 hover:decoration-orange-700 dark:text-orange-300 dark:hover:text-amber-200 dark:hover:decoration-amber-200";
const INLINE_CODE: &str = "box-decoration-clone rounded-md border border-stone-900/10 bg-stone-900/[0.05] px-1.5 py-0.5 font-mono text-[0.86em] text-orange-900 dark:border-white/10 dark:bg-white/[0.06] dark:text-amber-100";

pub struct Section {
    id: &'static str,
    title: &'static str,
    body: Vec<Node>,
}

pub enum Lang {
    Rust,
    Toml,
    Shell,
    Text,
}

pub fn section(id: &'static str, title: &'static str, body: Vec<Node>) -> Section {
    Section { id, title, body }
}

pub fn doc(slug: &str, title: &str, lead: &str, sections: Vec<Section>) -> Node {
    let contents: Vec<Node> = sections.iter().map(|part| li![a![href: format!("#{}", part.id), class: format!("block rounded-md border-l border-stone-900/10 py-1 pl-3 text-sm text-stone-600 transition hover:border-orange-400 hover:text-stone-950 dark:border-white/10 dark:text-stone-400 dark:hover:border-orange-400 dark:hover:text-white {FOCUS}"), part.title]]).collect();
    div![class: "min-w-0 2xl:grid 2xl:grid-cols-[minmax(0,1fr)_14rem] 2xl:gap-14",
        article![id: format!("doc-{slug}"), class: "min-w-0",
            header![class: "border-b border-stone-900/10 pb-10 dark:border-white/10",
                h1![class: "text-[clamp(2.2rem,3.4vw,3.75rem)] font-semibold leading-[1.05] tracking-[-0.03em] text-stone-950 dark:text-white", rich(title)],
                p![class: "mt-5 text-lg leading-8 text-stone-600 dark:text-stone-400", rich(lead)],
            ],
            sections.into_iter().map(|part| section![id: part.id, class: "scroll-mt-28 pt-14",
                h2![class: "text-[1.65rem] font-semibold tracking-tight text-stone-950 dark:text-white", rich(part.title)],
                part.body,
            ]).collect::<Vec<Node>>(),
        ],
        aside![class: "hidden 2xl:block",
            nav![aria-label: "On this page", class: "sticky top-28",
                p![class: "text-sm font-semibold text-stone-950 dark:text-white", "On this page"],
                ul![class: "mt-4 space-y-1", contents],
            ],
        ],
    ]
}

pub fn para(text: &str) -> Node {
    p![class: "mt-5 leading-7 text-stone-700 dark:text-stone-300", rich(text)]
}

pub fn bullets(items: &[&str]) -> Node {
    ul![class: "mt-5 list-disc space-y-2 pl-5 leading-7 text-stone-700 dark:text-stone-300 marker:text-orange-400", items.iter().map(|item| li![rich(item)]).collect::<Vec<Node>>()]
}

pub fn numbered(items: &[&str]) -> Node {
    ol![class: "mt-5 list-decimal space-y-2 pl-5 leading-7 text-stone-700 dark:text-stone-300 marker:font-semibold marker:text-orange-400", items.iter().map(|item| li![rich(item)]).collect::<Vec<Node>>()]
}

pub fn note(text: &str) -> Node {
    aside![class: "mt-6 rounded-2xl border border-orange-400/25 bg-gradient-to-br from-orange-500/[0.12] to-amber-400/[0.04] px-5 py-4 text-sm leading-6 text-stone-800 dark:text-stone-200", rich(text)]
}

pub fn table(head: &[&str], rows: &[&[&str]]) -> Node {
    div![class: "mt-6 overflow-x-auto rounded-2xl border border-stone-900/10 bg-white/70 dark:border-white/10 dark:bg-white/[0.02]",
        table![class: "w-full min-w-[34rem] text-left text-sm",
            thead![class: "bg-stone-900/[0.04] text-stone-950 dark:bg-white/[0.04] dark:text-white",
                tr![head.iter().map(|cell| th![scope: "col", class: "px-4 py-3 font-semibold", *cell]).collect::<Vec<Node>>()],
            ],
            tbody![class: "divide-y divide-stone-900/10 text-stone-700 dark:divide-white/[0.07] dark:text-stone-300",
                rows.iter().map(|row| tr![row.iter().map(|cell| td![class: "px-4 py-3 align-top leading-6", rich(cell)]).collect::<Vec<Node>>()]).collect::<Vec<Node>>(),
            ],
        ],
    ]
}

pub fn rich(text: &str) -> Node {
    text.split('`').enumerate().map(|(i, part)| match i % 2 {
        1 => code![class: INLINE_CODE, part],
        _ => linked(part),
    }).collect()
}

fn linked(text: &str) -> Node {
    let Some(open) = text.find('[') else { return bolded(text) };
    let Some(close) = text[open..].find("](").map(|at| open + at) else { return bolded(text) };
    let Some(end) = text[close..].find(')').map(|at| close + at) else { return bolded(text) };
    vec![bolded(&text[..open]), link(&text[close + 2..end], &text[open + 1..close]), linked(&text[end + 1..])].into()
}

fn bolded(text: &str) -> Node {
    text.split("**").enumerate().map(|(i, part)| match i % 2 {
        1 => strong![class: "font-semibold text-stone-950 dark:text-white", part],
        _ => branded(part),
    }).collect()
}

fn branded(text: &str) -> Node {
    text.split(BRAND).enumerate().flat_map(|(i, part)| [Node::from((i > 0).then(brand)), Node::text(part)]).collect()
}

pub fn brand() -> Node {
    strong![class: "font-black", BRAND]
}

pub fn to(href: &str) -> String {
    let docs = href == "/docs" || ["/docs/", "/docs#", "/docs?"].iter().any(|start| href.starts_with(start));
    if docs { format!("/v-{DOCS_VERSION}{href}") } else { href.to_string() }
}

pub fn link(href: &str, text: &str) -> Node {
    a![href: to(href), class: format!("{LINK} {FOCUS}"), text]
}

pub fn accent(text: &str) -> Node {
    span![class: GRADIENT, text]
}

pub fn title(id: &str, plain: &str, accented: &str) -> Node {
    h2![id: format!("{id}-title"), class: H2, plain, accent(accented)]
}

pub fn lead(text: &str) -> Node {
    p![class: "mt-6 max-w-[62ch] text-lg leading-8 text-stone-600 dark:text-stone-400 sm:text-xl sm:leading-9", rich(text)]
}

pub fn band(id: &str, body: Vec<Node>) -> Node {
    section![id: id, aria-labelledby: format!("{id}-title"), class: format!("relative scroll-mt-24 {PAD} py-24 sm:py-32"), body]
}

pub fn button(href: &str, label: &str, primary: bool) -> Node {
    let look = if primary {
        "bg-gradient-to-b from-orange-400 to-orange-600 text-stone-950 shadow-[0_14px_40px_-12px_rgba(249,115,22,0.85)] ring-1 ring-orange-300/60 hover:from-orange-300 hover:to-orange-500"
    } else {
        "border border-stone-900/15 bg-white/80 text-stone-950 backdrop-blur hover:border-stone-900/30 hover:bg-white dark:border-white/15 dark:bg-white/[0.05] dark:text-white dark:hover:border-white/30 dark:hover:bg-white/[0.09]"
    };
    a![href: to(href), class: format!("inline-flex items-center justify-center gap-2 rounded-full px-6 py-3 text-sm font-semibold transition {look} {FOCUS}"),
        label,
        span![aria-hidden: true, "→"],
    ]
}

pub fn art(src: &str, alt: &str, size: (u32, u32), lazy: bool, class: &str) -> Node {
    img![src: src, alt: alt, width: size.0, height: size.1, loading: lazy.then_some("lazy"), decoding: "async", class: format!("mix-blend-multiply {class}")]
}

pub fn code_block(lang: Lang, label: &str, source: &str) -> Node {
    let (name, pieces) = match lang {
        Lang::Rust => ("Rust", rust(source)),
        Lang::Toml => ("TOML", toml(source)),
        Lang::Shell => ("Shell", shell(source)),
        Lang::Text => ("Text", vec![("", source)]),
    };
    figure![class: "mt-6 overflow-hidden rounded-2xl border border-white/10 bg-[#140f0b] shadow-[0_24px_60px_-34px_rgba(0,0,0,0.9)]",
        figcaption![class: "flex min-w-0 items-center gap-2 border-b border-white/10 bg-white/[0.03] px-4 py-2.5",
            span![aria-hidden: true, class: "flex gap-1.5", span![class: "size-2.5 rounded-full bg-orange-500/70"], span![class: "size-2.5 rounded-full bg-amber-400/60"], span![class: "size-2.5 rounded-full bg-white/20"]],
            span![class: "truncate font-mono text-xs text-stone-300", if label.is_empty() { name } else { label }],
        ],
        pre![class: "overflow-x-auto p-4 font-mono text-[0.8125rem] leading-6 text-stone-100 sm:p-5", tabindex: 0, code![painted(pieces)]],
    ]
}

const COMMENT: &str = "text-stone-500 italic";
const STRING: &str = "text-emerald-300";
const NUMBER: &str = "text-violet-300";
const KEYWORD: &str = "text-orange-400";
const MACRO: &str = "text-amber-300";
const TYPE: &str = "text-rose-300";
const FUNCTION: &str = "text-yellow-200";
const PUNCT: &str = "text-stone-400";
const KEY: &str = "text-sky-300";
const COMMAND: &str = "font-semibold text-amber-300";
const FLAG: &str = "text-orange-300";
const PROMPT: &str = "select-none text-orange-500";

const KEYWORDS: &[&str] = &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while"];

fn painted(pieces: Vec<(&'static str, &str)>) -> Node {
    let mut merged: Vec<(&'static str, String)> = Vec::new();
    for (class, text) in pieces {
        match merged.last_mut() {
            Some((last, joined)) if *last == class => joined.push_str(text),
            _ => merged.push((class, text.to_string())),
        }
    }
    merged.into_iter().map(|(class, text)| if class.is_empty() { Node::text(text) } else { span![class: class, text] }).collect()
}

fn quoted(rest: &str) -> usize {
    let quote = rest.chars().next().unwrap_or('"');
    let mut escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == quote {
            return at + c.len_utf8();
        }
    }
    rest.len()
}

fn raw_string(rest: &str) -> Option<usize> {
    let hashes = rest.strip_prefix('r')?.chars().take_while(|c| *c == '#').count();
    let open = 1 + hashes;
    if !rest[open..].starts_with('"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    Some(rest[open + 1..].find(&close).map_or(rest.len(), |at| open + 1 + at + close.len()))
}

fn char_literal(rest: &str) -> Option<usize> {
    let mut chars = rest.char_indices().skip(1);
    let (_, first) = chars.next()?;
    if first == '\\' {
        return rest[2..].find('\'').map(|at| at + 3);
    }
    let (at, second) = chars.next()?;
    (second == '\'' && first != '\'').then_some(at + 1)
}

fn word_len(rest: &str, extra: &[char]) -> usize {
    rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || extra.contains(&c))).unwrap_or(rest.len())
}

fn number_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut at = 0;
    while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_' || (bytes[at] == b'.' && bytes.get(at + 1).is_some_and(u8::is_ascii_digit))) {
        at += 1;
    }
    at.max(1)
}

fn space_len(rest: &str) -> usize {
    rest.find(|c: char| !c.is_whitespace()).unwrap_or(rest.len())
}

fn rust(source: &str) -> Vec<(&'static str, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let c = rest.chars().next().unwrap_or(' ');
        let (class, len) = if rest.starts_with("//") {
            (COMMENT, rest.find('\n').unwrap_or(rest.len()))
        } else if let Some(len) = raw_string(rest) {
            (STRING, len)
        } else if c == '"' {
            (STRING, quoted(rest))
        } else if let Some(len) = (c == '\'').then(|| char_literal(rest)).flatten() {
            (STRING, len)
        } else if c.is_ascii_digit() {
            (NUMBER, number_len(rest))
        } else if c.is_alphabetic() || c == '_' {
            let len = word_len(rest, &[]);
            let word = &rest[..len];
            let after = &rest[len..];
            if after.starts_with('!') && !after.starts_with("!=") {
                (MACRO, len + 1)
            } else if KEYWORDS.contains(&word) {
                (KEYWORD, len)
            } else if word.starts_with(char::is_uppercase) {
                (TYPE, len)
            } else if after.starts_with('(') || after.starts_with("::<") {
                (FUNCTION, len)
            } else {
                ("", len)
            }
        } else if c.is_whitespace() {
            ("", space_len(rest))
        } else {
            (PUNCT, c.len_utf8())
        };
        out.push((class, &rest[..len]));
        at += len;
    }
    out
}

fn toml(source: &str) -> Vec<(&'static str, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut line_start = true;
    while at < source.len() {
        let rest = &source[at..];
        let c = rest.chars().next().unwrap_or(' ');
        let line_end = rest.find('\n').unwrap_or(rest.len());
        let (class, len) = if c == '#' {
            (COMMENT, line_end)
        } else if c == '"' {
            (STRING, quoted(rest))
        } else if c == '[' && line_start {
            (KEYWORD, rest[..line_end].find(']').map_or(line_end, |close| close + 1))
        } else if c.is_ascii_digit() {
            (NUMBER, number_len(rest))
        } else if c.is_alphabetic() || c == '_' {
            let len = word_len(rest, &['-', '.']);
            let word = &rest[..len];
            if line_start && rest[len..].trim_start_matches([' ', '\t']).starts_with('=') {
                (KEY, len)
            } else if word == "true" || word == "false" {
                (KEYWORD, len)
            } else {
                ("", len)
            }
        } else if c.is_whitespace() {
            ("", space_len(rest).min(rest.find('\n').map_or(rest.len(), |at| at + 1)))
        } else {
            (PUNCT, c.len_utf8())
        };
        let piece = &rest[..len];
        line_start = if piece.contains('\n') { true } else { line_start && piece.trim().is_empty() };
        out.push((class, piece));
        at += len;
    }
    out
}

fn shell(source: &str) -> Vec<(&'static str, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut command = true;
    let mut value = false;
    while at < source.len() {
        let rest = &source[at..];
        let c = rest.chars().next().unwrap_or(' ');
        let (class, len) = if c == '\n' {
            command = true;
            value = false;
            ("", 1)
        } else if command && rest.starts_with("$ ") {
            (PROMPT, 2)
        } else if c.is_whitespace() {
            value = false;
            ("", rest.find(|c: char| !c.is_whitespace() || c == '\n').unwrap_or(rest.len()))
        } else if c == '"' || c == '\'' {
            command &= value;
            (STRING, quoted(rest))
        } else {
            let len = rest.find(|c: char| c.is_whitespace() || c == '"' || c == '\'').unwrap_or(rest.len()).max(1);
            let word = &rest[..len];
            if value {
                ("", len)
            } else if command && word.contains('=') {
                value = true;
                (KEY, word.find('=').map_or(len, |equals| equals + 1))
            } else if command {
                command = false;
                (COMMAND, len)
            } else if word.starts_with('-') {
                (FLAG, len)
            } else {
                ("", len)
            }
        };
        out.push((class, &rest[..len]));
        at += len;
    }
    out
}
