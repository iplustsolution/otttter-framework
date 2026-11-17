const FULL: &str = r#"[app]
name = "my_app"

[server]
host = "127.0.0.1"
port = 3000

[tailwind]
cdn = "https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4"

[security]
cookies = []
hosts = []
https = false
proxies = []
roaming = false"#;

const PRODUCTION: &str = r#"[security]
cookies = ["session", "theme"]
hosts = ["example.com", "www.example.com"]
https = true"#;

const UNLISTED: &str = r#"src/admin/middleware.rs:2: this reads the cookie `session`, but only cookies listed in otttter.toml reach your code, so it would always be empty. Add it:

    [security]
    cookies = ["session"]"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Configuration · OTTTTER docs").description("Every section and key of otttter.toml: the app name, the listening address, Tailwind, and the [security] lists of cookies and host names.")
}

pub fn page() -> Node {
    doc("configuration", "Configuration", "An app is configured in one file, `otttter.toml`, at its root. `otttter new` writes it with every section below.", vec![
        section("file", "The file", vec![
            code_block(Lang::Toml, "otttter.toml", FULL),
        ]),
        section("keys", "Every key", vec![
            table(&["Key", "Default", "Meaning"], &[
                &["`[app] name`", "the folder name", "The app’s name: the fallback page title and the release binary’s file name."],
                &["`[server] host`", "`127.0.0.1`", "The address `otttter dev` and the release binary listen on. `--host` and `HOST` override it."],
                &["`[server] port`", "`3000`", "The port they listen on. `--port` and `PORT` override it."],
                &["`[tailwind] cdn`", "jsDelivr, Tailwind 4", "The Tailwind browser build that pages load during `otttter dev`. Released pages never use it."],
                &["`[tailwind] version`", "`4.3.5`", "The Tailwind standalone CLI version `otttter release` downloads and uses."],
                &["`[security] cookies`", "`[]`", "The names of the cookies your code reads. Every other cookie is removed before your code runs."],
                &["`[security] hosts`", "`[]`", "The host names the site answers for. Empty: every host is answered."],
                &["`[security] https`", "`false`", "The site is only reached over HTTPS: cookies are always `Secure` with the `__Host-` prefix, and `Strict-Transport-Security` is always sent."],
                &["`[security] proxies`", "`[]`", "Addresses of reverse proxies on other machines whose `X-Forwarded-For` and `X-Forwarded-Proto` are believed. A proxy on the same machine is always believed."],
                &["`[release] keep_unused`", "`false`", "`otttter release` leaves out files in a subfolder of `public/` whose name appears in no page, stylesheet or source file, and lists them. `true` ships every file. Files directly in `public/` (like `robots.txt`) and in `.well-known/` are always shipped."],
                &["`[security] roaming`", "`false`", "`true` leaves the visitor’s network out of the session binding, so changing network does not start a new session. See [Sessions](/docs/sessions#binding)."],
            ]),
        ]),
        section("cookies", "[security] cookies", vec![
            para("List the name of every cookie your middleware, pages and API routes read. Only these, plus OTTTTER’s own session cookies, ever reach your code: every other cookie the browser sends is removed before any of it runs. With the default empty list, your code sees no cookies at all."),
            bullets(&[
                "A cookie that arrives more than once under the same name is dropped entirely. Two copies is how a cookie planted from another subdomain shows up.",
                "A cookie whose value contains characters a cookie may not contain is dropped.",
                "Only the first 64 cookies of a request are looked at.",
                "Names containing `otttter` are reserved for OTTTTER’s own cookies, and the list refuses them.",
            ]),
            para("The build checks your code against the list. If a file reads `cookie!(\"name\")` and `name` is not listed, `otttter dev` and `otttter release` stop and show the file, the line and what to add:"),
            code_block(Lang::Text, "otttter dev", UNLISTED),
        ]),
        section("hosts", "[security] hosts", vec![
            para("List the host names your site answers for. When the list is not empty, a request whose `Host` header is anything else gets `421` and nothing runs: no middleware, no page, and no cookies are set."),
            code_block(Lang::Toml, "otttter.toml", PRODUCTION),
            bullets(&[
                "`*.example.com` matches exactly one extra label: `www.example.com`, but not `a.b.example.com` and not `example.com` itself.",
                "Ports and a trailing dot in the `Host` header are ignored, and letter case does not matter.",
                "`localhost`, `127.0.0.1` and `[::1]` are always accepted, so health checks and local runs keep working.",
                "An entry that is not a host name, such as `https://example.com` or `example.com/path`, stops the build with a message.",
                "The default empty list answers every host.",
            ]),
            para("Set `hosts` once you know your domain. Without it, anyone can point their own domain name at your server and it will answer."),
        ]),
    ])
}
