const ADMIN: &str = r#"pub fn middleware() -> Next {
    if cookie!("session").is_empty() {
        return Next::redirect("/login");
    }
    next().header("x-frame-options", "DENY")
}"#;

const ADMIN_TOML: &str = r#"[security]
cookies = ["session"]"#;

const API_KEY: &str = r#"pub fn middleware() -> Option<Response> {
    if !secure_eq(&headers!("x-api-key"), "replace-with-a-real-secret") {
        return Some(Response::unauthorized("send x-api-key"));
    }
    None
}"#;

const ORDER: &str = r#"src/middleware.rs                    every URL
src/admin/middleware.rs              /admin and everything below it
src/admin/users/middleware.rs        /admin/users and everything below it
src/api/users/[id]/middleware.rs     /api/users/42, /api/users/42/posts, …
src/(auth)/middleware.rs             only the pages and API routes inside (auth)"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Middleware · OTTTTER docs").description("Run code before every request in a folder with middleware.rs: order, stopping requests, headers and their precedence, route groups, and fail-closed behaviour.")
}

pub fn page() -> Node {
    doc("middleware", "Middleware", "A `middleware.rs` runs before every request to a URL in its folder and below. It lets the request through, adds headers, or answers it right away.", vec![
        section("file", "The middleware file", vec![
            para("A middleware exports `pub fn middleware()`. It reads the request with the same macros as an API route, and returns what should happen next:"),
            code_block(Lang::Rust, "src/admin/middleware.rs", ADMIN),
            para("A cookie reaches your code only when its name is listed in `otttter.toml`, and the build stops if this file reads one that is not (see [Configuration](/docs/configuration#cookies)):"),
            code_block(Lang::Toml, "otttter.toml", ADMIN_TOML),
            table(&["Return", "Effect"], &[
                &["`next()`", "let the request through"],
                &["`next().header(name, value)`", "let it through and add a header to whatever answers it"],
                &["`Next::respond(response)`", "answer with this response instead"],
                &["`Next::redirect(url)`", "answer with a `307` redirect to `url`, an address on this site"],
                &["`()`", "let the request through"],
                &["`Response`", "answer with it"],
                &["`Option<Response>`", "`Some` answers, `None` lets the request through"],
                &["`Result<T, Response>`", "`Err` answers, `Ok` is handled like `T`"],
            ]),
            para("Like a handler, it can also take the whole request: `pub fn middleware(request: Request) -> Next`."),
            code_block(Lang::Rust, "src/api/users/middleware.rs", API_KEY),
            note("Compare secrets with `secure_eq`, not `==`. `==` stops at the first character that differs, so its timing tells an attacker how much of a guess was right. `secure_eq` always looks at every byte."),
            note("`Next::redirect` only goes to an address on this site: one that starts with a single `/`, or with `?` or `#`, with no backslash, space or control character. So `Next::redirect(&query!(\"next\"))` cannot be turned into a link that sends your visitors to another website: an address like `//evil.test`, `https://…` or `javascript:…` is refused, the visitor gets a `500`, and the reason is printed on the server. To send someone to another site on purpose, answer with `Next::respond(Response::redirect_external(\"https://…\"))`."),
        ]),
        section("order", "Which middleware runs, and in what order", vec![
            para("Every middleware whose folder holds the URL runs, outermost first. Any of them can stop the request, and then the ones further in do not run."),
            code_block(Lang::Text, "src/", ORDER),
            para("At the same depth, a plain folder runs before a dynamic one. A middleware in a dynamic folder reads its own part of the URL with `param!`."),
        ]),
        section("guards", "What it guards", vec![
            para("Middleware runs for every kind of request under its folder, so there is no way around it:"),
            bullets(&[
                "pages, both full page loads and in-site navigations,",
                "API routes (`action.rs`),",
                "files from `public/`: `src/admin/middleware.rs` also guards `public/admin/report.pdf`,",
                "URLs that turn out not to exist, which still get the headers it added.",
            ]),
            para("Only OTTTTER’s own files skip it: the CSS files and the navigation module under `/_o/` in the release binary, and under `/__otttter/` in development. They are the same for every visitor and hold nothing private. The browser module of interactive pages is the exception: it holds page code, so it is served through the middleware that guards the URLs it is requested at."),
        ]),
        section("groups", "Middleware in route groups", vec![
            para("A middleware directly inside a route group, such as `src/(auth)/middleware.rs`, guards exactly the pages and API routes of that group: `/login` and `/register`, but not `/` or `/docs`. Since a group is not a URL, it guards no `public/` files. A middleware in a real folder below a group, like `src/(staff)/admin/middleware.rs`, guards every URL under `/admin`, files included, like any other folder."),
        ]),
        section("headers", "Headers and their precedence", vec![
            para("Headers added with `next().header(..)` are put on whatever answers the request: the page, the API route, the file, the `404` page, or the response of a middleware further in that stopped it. When two set the same header, the most specific wins:"),
            numbered(&[
                "a header the page or API route set itself,",
                "then the innermost middleware, such as `src/admin/middleware.rs`,",
                "then outer middleware, such as `src/middleware.rs`,",
                "then OTTTTER’s own security headers, which apply when nobody set the header.",
            ]),
            para("`set-cookie` is the exception: every middleware’s `set-cookie` is added, none replaces another. Headers that frame the response, like `content-length`, cannot be set; trying it answers the request with `500`."),
        ]),
        section("fail-closed", "When middleware fails, nothing passes", vec![
            bullets(&[
                "A middleware that panics stops the request with `500`. The page, file or API route behind it never runs.",
                "In development, middleware and API routes run in a separate process. While that process is not running, after a failed build for example, the development server serves no page or file unguarded: it answers `503`, or shows the build error.",
                "A request rejected by the cross-site check (see [API routes](/docs/api-routes#cross-site)) is refused before any middleware runs.",
            ]),
        ]),
        section("caching", "Caching behind middleware", vec![
            para("A middleware may let one visitor in and keep the next one out, so a shared cache must never keep what it guarded and hand it to someone else. When at least one middleware ran, the answer’s `cache-control` is made private: `public` is removed and `private` is added, unless it already says `private` or `no-store`. A middleware that sets `cache-control` itself decides instead, with one exception: a response that sets a cookie is never sent with `public` or `s-maxage`, even if a middleware asked for it."),
        ]),
        section("interactive", "Middleware and interactive pages", vec![
            para("An [interactive page](/docs/interactive) cannot sit in a folder or route group that has its own `middleware.rs`. The page’s code becomes part of the browser module that visitors download, so a guard on that folder could not protect it, and the build stops and explains this. Load protected data from an `action.rs` inside the guarded folder instead. A site-wide `src/middleware.rs` is fine: it runs for the browser module too, which is served through it."),
        ]),
    ])
}
