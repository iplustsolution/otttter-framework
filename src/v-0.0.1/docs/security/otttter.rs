const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data: https:; media-src 'self' data: https:; connect-src 'self'; frame-src 'self' https:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'";

const OWN_POLICY: &str = r#"pub fn middleware() -> Next {
    next().header("content-security-policy", "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; img-src 'self'; frame-ancestors 'none'")
}"#;

const SECURE_EQ: &str = r#"pub fn middleware() -> Option<Response> {
    if !secure_eq(&headers!("x-api-key"), "replace-with-a-real-secret") {
        return Some(Response::unauthorized("send x-api-key"));
    }
    None
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Security · OTTTTER docs").description("What OTTTTER protects by default: a strict HTTP parser and limits, security headers, a Content-Security-Policy, cross-site request protection, private caching and safe URLs. And what you still need in front of it.")
}

pub fn page() -> Node {
    doc("security", "Security", "The protections on this page are on in every OTTTTER app. Two of them, the cookie and host lists, are configured in `otttter.toml`. The last section lists what they do not cover.", vec![
        section("parser", "A strict HTTP parser, with limits", vec![
            para("Every request is read by OTTTTER’s own HTTP/1.1 parser before any of your code runs. Anything ambiguous is refused, because two parsers that disagree (yours and a proxy’s) are how request smuggling, cache poisoning and path tricks work."),
            table(&["What", "Rule", "Answer"], &[
                &["Request line and headers", "at most 16 KiB, read within 10 seconds", "`431` / `408`"],
                &["Request target", "at most 8 KiB, visible ASCII only, no `#`", "`414` / `400`"],
                &["Headers", "at most 100; valid names; no space before `:`; no folded lines", "`431` / `400`"],
                &["Line endings", "CRLF only", "`400`"],
                &["Method", "case-sensitive; `CONNECT` and unknown methods refused", "`501`"],
                &["Version", "HTTP/1.0 and HTTP/1.1", "`505`"],
                &["`Host`", "exactly one on HTTP/1.1", "`400`"],
                &["`Content-Length` and `Transfer-Encoding`", "never both; only `chunked`", "`400` / `501`"],
                &["Body", "at most 1 MiB, read within 30 seconds", "`413` / `408`"],
                &["Path", "strict percent-encoding, UTF-8; no `.` or `..`; no encoded `/`, `\\` or NUL", "`400`"],
                &["Query", "strict percent-encoding, UTF-8; at most 256 pairs", "`400`"],
            ]),
            para("Each connection carries one request and is closed after the answer, so a second request can never hide inside the first. At most 1024 connections are served at once; past that, new ones get a quick `503`. A client that reads the answer too slowly is cut off, so it cannot hold a connection open for hours."),
        ]),
        section("headers", "Security headers on every response", vec![
            para("Every response gets these headers, unless your page, route or middleware sets the same header itself:"),
            table(&["Header", "Value", "Effect"], &[
                &["`X-Content-Type-Options`", "`nosniff`", "browsers never guess a different type than the one sent"],
                &["`Referrer-Policy`", "`strict-origin-when-cross-origin`", "other sites learn where a visitor came from, never the path or query"],
                &["`X-Frame-Options`", "`SAMEORIGIN`", "other sites cannot put yours in a frame"],
                &["`Cross-Origin-Opener-Policy`", "`same-origin-allow-popups`", "windows from other sites cannot script yours"],
                &["`Permissions-Policy`", "`camera=(), microphone=(), geolocation=(), payment=(), usb=()`", "those browser features are off"],
                &["`Cache-Control`", "`no-store`", "only when the response sets no caching of its own"],
                &["`Strict-Transport-Security`", "`max-age=31536000`", "only on answers to requests that arrived over HTTPS (`x-forwarded-proto: https`): browsers then use HTTPS for a year"],
            ]),
        ]),
        section("allow-lists", "Allowed cookies and host names", vec![
            para("Two lists in `otttter.toml` decide what reaches your app. `[security] cookies` names the cookies your code reads: every other cookie, a cookie sent twice under the same name, and a cookie with an invalid value are removed before any of your code runs, and the build stops if your code reads a cookie that is not listed. `[security] hosts` names the host names the site answers for: any other `Host` gets `421` and nothing runs. See [Configuration](/docs/configuration)."),
        ]),
        section("csp", "Content-Security-Policy", vec![
            para("Every HTML response of the release binary, including the `404` page and HTML from an API route, gets this policy unless it already has one:"),
            code_block(Lang::Text, "content-security-policy", CSP),
            para("Scripts may come only from your own site and WebAssembly may run, which is what the navigation module needs. Inline scripts, `onclick=` style attributes, `javascript:` links and scripts from other hosts do not run, so text that slips into a page can never run as code. Forms post only to your site, and plugins are off."),
            para("To use a different policy, set the header yourself, for example in your root middleware:"),
            code_block(Lang::Rust, "src/middleware.rs", OWN_POLICY),
            para("Keep `script-src 'self' 'wasm-unsafe-eval'` in your policy. Without it the navigation module cannot start, and every link becomes a full page load."),
        ]),
        section("csrf", "Cross-site request protection", vec![
            para("Another website can make a visitor’s browser send a request to yours, with your cookies attached. Browsers say where a request comes from, with `Sec-Fetch-Site`, or `Origin` in older ones. OTTTTER refuses a `POST`, `PUT`, `PATCH` or `DELETE` that a browser sent from another site with `403`, before any middleware or handler runs. A sibling subdomain counts as another site. Requests that are not from a browser page, such as `curl`, another server or a mobile app, carry neither header and pass."),
            para("An API meant to be called from other websites opts in by exporting `pub fn options()` in its `action.rs` and answering the CORS preflight itself; OTTTTER then leaves that route’s requests alone. See [API routes](/docs/api-routes#cross-site) for an example."),
        ]),
        section("sessions", "Signed navigation tokens", vec![
            para("Each browser gets a session in two cookies signed with HMAC-SHA256: `otttter-session` (`HttpOnly`, `SameSite=Lax`) and `otttter-token` (`SameSite=Strict`). Over HTTPS they are named `__Host-otttter-session` and `__Host-otttter-token` and carry `Secure`, and the `__Host-` prefix makes browsers refuse any attempt by another subdomain to set or overwrite them. An in-site navigation request must carry both the session cookie and the token in a header, matching each other, or it is answered with an empty `204` and runs nothing; the browser then loads the page normally. The check runs before any middleware. See [Sessions and request tokens](/docs/sessions)."),
        ]),
        section("escaping", "Escaped text and blocked URLs", vec![
            para("Text and attribute values in pages are always escaped, so a value from the request can never become markup. URL attributes such as `href`, `src` and `action` never keep a `javascript:` or `vbscript:` URL, or a `data:` URL outside images and media: it is replaced by `about:blank#blocked`. So `a![href: query!(\"next\")]` cannot become a script, whatever a visitor sends."),
            para("On interactive pages and pages rendered per request, a class name the build did not see in the page’s source is dropped, so text from a visitor can never select a style."),
        ]),
        section("redirects", "Redirects stay on the site", vec![
            para("`Response::redirect`, `redirect_permanent`, `see_other` and `Next::redirect` accept only an address on the same site: it starts with a single `/`, or with `?` or `#`, and contains no backslash, space or control character. Anything else, such as `//evil.test`, `https://…`, `/\\evil.test` or `javascript:…`, is refused with a `500`, and the reason is printed on the server. A redirect target taken from the request therefore cannot become an open redirect. `Response::redirect_external(\"https://…\")` is the deliberate way to another site."),
        ]),
        section("caching", "Private caching behind middleware", vec![
            para("When a middleware guarded a request, its answer is made private for caches: `public` is removed and `private` added. A login check in middleware can never let a CDN keep one visitor’s page and give it to the next. A middleware that sets `cache-control` itself decides instead."),
            para("A response that sets a cookie is never sent with `public` or `s-maxage`, even if a middleware asked for it, so a shared cache never hands one visitor’s cookie to another."),
        ]),
        section("responses", "Responses that cannot break", vec![
            bullets(&[
                "OTTTTER writes `Content-Length` and `Connection` itself. A handler cannot set framing headers, a header value with a line break, or an invalid status: such a response is replaced by a plain `500`, and the reason is printed on the server.",
                "A panicking handler, page or middleware answers `500`, and its details never reach the client.",
                "JSON bodies are parsed strictly: duplicate keys, which different parsers resolve differently, are refused, and so is nesting deeper than 128 levels.",
            ]),
        ]),
        section("secure-eq", "Comparing secrets", vec![
            para("Compare API keys, tokens and session values with `secure_eq`, which is in the prelude. `==` stops at the first character that differs, so its timing tells an attacker how many leading characters were right. `secure_eq` always looks at every byte."),
            code_block(Lang::Rust, "src/api/middleware.rs", SECURE_EQ),
        ]),
        section("build", "The build", vec![
            bullets(&[
                "The release binary does not contain the folder paths of the machine that built it: your home folder and project path are rewritten in the compiled code.",
                "Tailwind’s standalone CLI is downloaded over HTTPS only, also across redirects, and the download is only installed once it is complete.",
                "The development server answers only requests addressed to `localhost` or an IP address, so a website that points its own domain at your computer cannot read your app through your browser.",
            ]),
        ]),
        section("your-part", "What you still do", vec![
            para("These are outside what the binary can do for you:"),
            bullets(&[
                "HTTPS. The binary speaks plain HTTP. Put it behind a reverse proxy that terminates TLS and sends `X-Forwarded-Proto: https`: only then does OTTTTER use the `__Host-` cookies with `Secure` and add `Strict-Transport-Security`. See [Deployment](/docs/deployment#proxy).",
                "Host names. Set `[security] hosts` to your domain names, so the binary does not answer for any name someone points at it.",
                "Rate limiting. OTTTTER limits sizes, time and open connections, but not how many requests one client may send. Limit that at the proxy. `Response::too_many_requests` exists for limits you write yourself.",
                "Listening address. The default host is `127.0.0.1`, which only the same machine can reach. Bind to `0.0.0.0` only when nothing else stands in front of the binary.",
                "Your own code: who may do what, input validation, and secrets in environment variables rather than in source files.",
            ]),
        ]),
    ])
}
