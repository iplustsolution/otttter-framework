const HELLO: &str = r#"pub fn get() -> Json {
    json!({ "hello": query!("name", "world") })
}

pub fn post() -> Response {
    if body!("name").is_empty() {
        return Response::bad_request("`name` is required");
    }
    Response::json(json!({ "created": body!("name") })).status(201)
}"#;

const USER: &str = r#"pub fn get() -> Option<Json> {
    let id: u64 = param!("id").parse().ok()?;
    Some(json!({ "id": id, "name": "Ada" }))
}

pub fn delete() {}"#;

const WHOLE: &str = r#"pub fn post(request: Request) -> Result<Json, Response> {
    let body = request.json()?;
    let title = body.get("title").and_then(Json::as_str).unwrap_or("untitled");
    Ok(json!({ "title": title, "from": request.peer().map(|peer| peer.to_string()) }))
}"#;

const JSON: &str = r#"let tags = vec!["rust", "web"];
let user = json!({
    "id": 42,
    "name": query!("name"),
    "admin": false,
    "tags": tags,
    "manager": null,
    "address": { "city": "Oslo", "zip": "0150" },
});"#;

const HEADERS: &str = r#"pub fn get() -> Response {
    Response::text("cached for a minute").header("cache-control", "public, max-age=60")
}

pub fn post() -> Response {
    Response::see_other("/")
        .append_header("set-cookie", "theme=dark; Path=/; SameSite=Lax")
        .append_header("set-cookie", "seen=1; Path=/; HttpOnly; SameSite=Lax")
}"#;

const CORS: &str = r#"pub fn options() -> Response {
    Response::no_content()
        .header("access-control-allow-origin", "https://app.example.com")
        .header("access-control-allow-methods", "POST")
        .header("access-control-allow-headers", "content-type")
}

pub fn post() -> Response {
    Response::json(json!({ "ok": true })).header("access-control-allow-origin", "https://app.example.com")
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("API routes · OTTTTER docs").description("Answer HTTP requests from action.rs: one function per method, the request macros, json!, Response helpers, automatic HEAD, OPTIONS and 405, and body limits.")
}

pub fn page() -> Node {
    doc("api-routes", "API routes", "An `action.rs` answers HTTP requests at its folder’s URL. Each HTTP method it answers is one exported function.", vec![
        section("methods", "One function per method", vec![
            para("Name the function after the method, in lowercase: `get`, `head`, `post`, `put`, `patch`, `delete`, `options`, `trace` or `query`. Each must be `pub`, and the file must export at least one."),
            code_block(Lang::Rust, "src/api/hello/action.rs", HELLO),
            para("`GET /api/hello?name=Ada` answers `{\"hello\":\"Ada\"}`. A `POST` with the JSON body `{\"name\":\"otter\"}` or the form body `name=otter` answers `201` with `{\"created\":\"otter\"}`."),
        ]),
        section("automatic", "What OTTTTER answers for you", vec![
            table(&["Request", "Without your own function"], &[
                &["`HEAD`", "runs `get` and sends its status and headers without the body"],
                &["`OPTIONS`", "`204 No Content` with an `Allow` header listing the methods"],
                &["any other method the file does not export", "`405` with `Allow` and a JSON error"],
                &["`CONNECT` or an unknown method", "`501`, before any route runs"],
            ]),
            para("A handler that panics costs only that request: it is answered with `500`, the panic message stays in the server’s output, and the server keeps running."),
        ]),
        section("request", "Reading the request", vec![
            para("Five macros read the request being answered, without passing it around. They return a `String`, empty when the value is missing, so there is nothing to unwrap."),
            table(&["Macro", "Gives"], &[
                &["`query!(\"name\")`", "`?name=…` from the URL"],
                &["`param!(\"id\")`", "the value of the `[id]` folder in the URL"],
                &["`body!()`", "the whole request body as text"],
                &["`body!(\"name\")`", "one field of a JSON object or form body"],
                &["`headers!(\"authorization\")`", "a request header, in any letter case"],
                &["`cookie!(\"session\")`", "a cookie, if its name is listed in `otttter.toml` (see [Configuration](/docs/configuration#cookies))"],
                &["`query!(\"page\", \"1\")`", "the value, or `\"1\"` when it is missing or empty"],
                &["`query!()`, `param!()`, `body!()` …", "with no name: every value, as `(name, value)` pairs (`body!()` is the exception: the raw body)"],
            ]),
            para("A JSON field that is not a string comes back as its JSON text: `3`, `true` or `[\"x\"]`, and `null` comes back empty. The macros work in `action.rs`, `middleware.rs`, `otttter.rs` and `layout.rs`, while a request is being answered."),
        ]),
        section("params", "Dynamic folders", vec![
            para("In `src/api/users/[id]/action.rs`, `param!(\"id\")` is that part of the URL, already percent-decoded. Return `Option` to answer `404` for a value you cannot use:"),
            code_block(Lang::Rust, "src/api/users/[id]/action.rs", USER),
        ]),
        section("whole-request", "The whole request", vec![
            para("A handler can take the request as its one argument, for raw bytes, every value of a repeated query parameter, the client address, or a parsed JSON value:"),
            code_block(Lang::Rust, "src/api/posts/action.rs", WHOLE),
            para("`Request` has `method()`, `path()`, `query(name)`, `query_all(name)`, `header(name)`, `header_all(name)`, `cookie(name)`, `param(name)`, `body()`, `text()`, `json()`, `form()` and `peer()`. `text()`, `json()` and `form()` return `Result<_, Response>` with a ready `400`, so `?` works."),
        ]),
        section("json", "Building JSON", vec![
            para("`json!` writes JSON with JSON syntax, and any value can be a Rust expression: strings, numbers, booleans, `null`, arrays, objects, `Vec`s and other `Json` values."),
            code_block(Lang::Rust, "", JSON),
            para("Output escapes `<`, `>` and `&` too, so JSON is safe to place inside HTML. Numbers keep their exact text, so large IDs are never rounded."),
        ]),
        section("returns", "What a handler returns", vec![
            table(&["Return type", "Response"], &[
                &["`Json`", "`200`, `application/json`"],
                &["`String` or `&str`", "`200`, `text/plain; charset=utf-8`"],
                &["`()`", "`204 No Content`"],
                &["`Response`", "exactly what you built"],
                &["`(201, value)`", "the value, with that status"],
                &["`Option<T>`", "`T`, or `404` for `None`"],
                &["`Result<T, E>`", "either side, so `?` works with `Response` errors"],
            ]),
        ]),
        section("response", "Response helpers", vec![
            table(&["Helper", "Status"], &[
                &["`Response::ok()`, `Response::new(status)`", "`200`, or any status from 200 to 599"],
                &["`Response::json(value)`, `text(..)`, `html(..)`, `bytes(body, content_type)`", "`200` with that body and type"],
                &["`Response::no_content()`", "`204`"],
                &["`Response::redirect(url)`, `redirect_permanent(url)`, `see_other(url)`", "`307`, `308`, `303`, to an address on this site only"],
                &["`Response::redirect_external(url)`", "`307` to a full `https://` or `http://` address on another site"],
                &["`Response::bad_request(msg)`, `unauthorized`, `forbidden`, `conflict`, `unprocessable`, `too_many_requests`", "`400`, `401`, `403`, `409`, `422`, `429`, as `{\"error\": msg}`"],
                &["`Response::not_found()`, `internal_error()`", "`404`, `500`, with a fixed message"],
                &["`Response::error(status, msg)`", "any status, as `{\"error\": msg}`"],
            ]),
            para("`redirect`, `redirect_permanent` and `see_other` accept only an address on the same site: it must start with a single `/`, or with `?` or `#`, and contain no backslash, space or control character. Anything else, such as `//evil.test`, `https://…`, `/\\evil.test` or `javascript:…`, is refused: the visitor gets a `500` and the reason is printed on the server. So a redirect target taken from the request can never send a visitor to another website. To do that on purpose, use `Response::redirect_external(\"https://…\")`."),
            para("Chain `.status(code)`, `.header(name, value)` (replaces) or `.append_header(name, value)` (adds, for several `set-cookie`):"),
            code_block(Lang::Rust, "src/api/prefs/action.rs", HEADERS),
            para("Without a `cache-control` header, a response is sent with `Cache-Control: no-store`. A response that sets a cookie is never sent with `public` or `s-maxage`, so the `POST` above stays private. `Response::html` sends HTML exactly as you wrote it, so escape anything that came from the request, or use a page instead."),
            note("OTTTTER writes the framing itself. A handler that sets `content-length`, `transfer-encoding` or `connection`, a header value with a line break, a status outside 200–599, or a body on a `204`, does not send a broken response: the client gets a plain `500` and the reason is printed on the server."),
        ]),
        section("bodies", "Request bodies", vec![
            bullets(&[
                "A body is parsed only when an API route matches the URL, and never on `GET`, `HEAD`, `OPTIONS` or `TRACE`, where a body has no meaning: there `body!(\"name\")` is always empty.",
                "A body that says it is JSON (`application/json` or `+json`), a form (`application/x-www-form-urlencoded`) or text (`text/*`) and is not valid is answered with `400` before your handler runs. A form value that contains a NUL character is one such invalid body.",
                "JSON is parsed strictly: duplicate keys, trailing commas, comments and nesting deeper than 128 levels are refused.",
                "A body larger than 1 MiB is refused with `413`. See [Security](/docs/security#parser) for the other limits.",
            ]),
        ]),
        section("cross-site", "Requests from other websites", vec![
            para("A `POST`, `PUT`, `PATCH` or `DELETE` that a browser sends from another website is refused with `403` before any middleware or handler runs. Requests that do not come from a browser page, such as `curl` or another server, are not affected."),
            para("An API meant to be called from other sites opts out by exporting `options` and answering the CORS preflight itself:"),
            code_block(Lang::Rust, "src/api/public/action.rs", CORS),
        ]),
    ])
}
