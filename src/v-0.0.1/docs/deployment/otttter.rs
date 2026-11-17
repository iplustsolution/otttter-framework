const RUN: &str = r#"otttter start
otttter start --port 8080
./build/my_app --host 0.0.0.0 --port 8080
PORT=8080 ./build/my_app"#;

const LOG: &str = "2026-11-16T10:13:25.791Z 4c79e74154bfacc6 GET /docs 200 1396b 0.1ms 127.0.0.0";

const CADDY: &str = r#"example.com {
    reverse_proxy 127.0.0.1:3000
}"#;

const NGINX: &str = r#"server {
    listen 443 ssl;
    server_name example.com;
    ssl_certificate     /etc/ssl/example.com.pem;
    ssl_certificate_key /etc/ssl/example.com.key;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-For $remote_addr;
    }
}"#;

const SYSTEMD: &str = r#"[Unit]
Description=my_app
After=network.target

[Service]
ExecStart=/opt/my_app/my_app --host 127.0.0.1 --port 3000
Restart=on-failure
DynamicUser=yes
StateDirectory=my_app
EnvironmentFile=/etc/my_app/env
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Deployment · OTTTTER docs").description("Build an OTTTTER app into one binary with otttter release, run it with otttter start, choose its address, and put it behind a reverse proxy.")
}

pub fn page() -> Node {
    doc("deployment", "Deployment", "An OTTTTER app ships as one file. Build it, copy it to a server, run it behind a proxy that handles HTTPS.", vec![
        section("release", "Build the release binary", vec![
            code_block(Lang::Shell, "", "otttter release"),
            para("Run it in the app’s folder. It goes through these steps and prints each one:"),
            table(&["Step", "What happens"], &[
                &["Rendering routes", "Every page is rendered to HTML. Pages that read the request are rendered once with an empty request, for their CSS."],
                &["Getting Tailwind CSS", "Tailwind’s standalone CLI, the version in `otttter.toml`, is downloaded once into `~/.otttter/tailwind/`."],
                &["Generating per-route CSS", "Each page gets CSS for exactly the classes it uses. Every class is renamed to a short name, and each page is minified to one line."],
                &["Building optimized binary", "`cargo build --release` with size optimization, link-time optimization across all crates, one codegen unit and stripped symbols."],
                &["Compressing binary", "With UPX installed, the binary is packed with `--best --lzma` and tested; if packing or the test fails, the original is kept. UPX is not used on macOS, where packed binaries fail code signing."],
            ]),
            para("It ends with a table of every page, with the size of its HTML and CSS, every API route with its methods, and the path and size of the binary: `build/my_app`."),
        ]),
        section("contents", "What the binary contains", vec![
            bullets(&[
                "the HTML of every page rendered at build time, and the code of every page rendered per request,",
                "each page’s CSS file,",
                "every file in `public/`, except hidden files whose names start with `.`,",
                "the navigation module and its loader script, and the browser module when the app has interactive pages,",
                "your API routes and middleware, compiled in,",
                "a `404` page.",
            ]),
            para("Nothing is read from disk while it runs, so the binary is the whole site. It is built for the machine you run `otttter release` on: to deploy to a Linux server, build on Linux with the same processor type. The folder paths of the build machine are rewritten in the binary, so it does not carry your home folder or project location."),
            para("An app with API routes, middleware or pages rendered per request is compiled so that a panic costs one request a `500` and the server keeps running. A site with only prebuilt pages has none of that code to run."),
        ]),
        section("run", "Run it", vec![
            code_block(Lang::Shell, "", RUN),
            para("`otttter start` runs the latest release binary of the app you are in, and passes `--host` and `--port` on to it. On Linux and macOS the binary replaces the `otttter` process, so signals from a process manager reach the server directly. Without a release build, it tells you to run `otttter release` first."),
            table(&["Setting", "Wins over"], &[
                &["`--host` and `--port` flags", "everything"],
                &["`HOST` and `PORT` environment variables", "`otttter.toml`"],
                &["`[server]` in `otttter.toml`", "the defaults, `127.0.0.1` and `3000`"],
            ]),
            para("The binary prints the address it listens on, for example `my_app is running on http://127.0.0.1:3000`, and then serves until it is stopped."),
        ]),
        section("environment", "Environment variables", vec![
            table(&["Variable", "Values", "Effect"], &[
                &["`HOST`, `PORT`", "an address, a port", "where the binary listens, unless `--host` or `--port` is given"],
                &["`OTTTTER_SECRET`", "at least 32 random characters", "the key that signs session cookies. Unset, a random one is made at every start. Set it to keep sessions across restarts, or to share them between instances behind one load balancer. A shorter value, or one that is not valid text, makes the server refuse to start. See [Sessions and request tokens](/docs/sessions)."],
                &["`OTTTTER_LOG`", "`off` (default), `text`, `json`", "no request log, or its format when you turn it on"],
            ]),
        ]),
        section("log", "Request log", vec![
            para("A released binary prints no request log: which URLs were visited is not shown in the terminal. Start it with `OTTTTER_LOG=text` and it writes one line per request to standard error:"),
            code_block(Lang::Text, "stderr", LOG),
            table(&["Field", "Example"], &[
                &["time, in UTC", "`2026-11-16T10:13:25.791Z`"],
                &["request id, also sent as the `x-request-id` response header", "`4c79e74154bfacc6`"],
                &["method and path", "`GET /docs`"],
                &["status", "`200`"],
                &["response body size", "`1396b`"],
                &["duration", "`0.1ms`"],
                &["client address, shortened: an IPv4 address with its last part set to 0, an IPv6 address cut to its first 48 bits", "`127.0.0.0`"],
            ]),
            para("The query string, headers, cookies and bodies are never logged. A request the parser rejects is logged with `-` for the method and the path. With `OTTTTER_LOG=json` each line is a JSON object with the same fields. Behind a proxy, the address is the proxy’s."),
            para("Lines are written by a separate thread from a queue of 4096. If the log output blocks, lines are dropped rather than requests delayed."),
        ]),
        section("proxy", "Behind a reverse proxy", vec![
            para("The binary speaks plain HTTP. In production, keep it on `127.0.0.1` and put a reverse proxy in front of it for HTTPS, HTTP/2 and rate limiting. With Caddy, which obtains TLS certificates by itself:"),
            code_block(Lang::Text, "Caddyfile", CADDY),
            para("With nginx:"),
            code_block(Lang::Text, "/etc/nginx/sites-enabled/my_app", NGINX),
            bullets(&[
                "Pass the original `Host` header to the binary (nginx needs `proxy_set_header Host $host`). Older browsers send only `Origin` on a form post, and OTTTTER compares it with `Host` to tell your own site from another one.",
                "Set `[security] https = true` in `otttter.toml` once the site is only reached over HTTPS. OTTTTER then always names its cookies with the `__Host-` prefix, marks them `Secure`, and adds `Strict-Transport-Security` to every answer. Without it, this turns on only for requests where the proxy sends `X-Forwarded-Proto: https` (nginx needs the line above; Caddy sends it by default). See [Sessions and request tokens](/docs/sessions).",
                "The proxy must send the visitor’s address in `X-Forwarded-For` (nginx needs the line above; Caddy sends it by default). Sessions are bound to the visitor’s network, and without the header every visitor looks like the proxy.",
                "`X-Forwarded-Proto` and `X-Forwarded-For` are believed only from a proxy on the same machine, or from an address listed in `[security] proxies`. From anyone else they are removed before your code runs, so a visitor cannot forge them.",
                "Set `[security] hosts` in `otttter.toml` to the names in your proxy configuration, such as `[\"example.com\"]`. See [Configuration](/docs/configuration#hosts).",
                "Behind a proxy, `request.peer()` is the proxy’s address. `request.client()` and `client!()` give the visitor’s.",
                "Keep the proxy’s request and response buffering on (both are on by default in nginx and Caddy). The binary gives every connection its own thread, up to 1024 at once and 256 from one address, and the proxy is what absorbs slow connections.",
                "The binary closes the connection after every answer (`Connection: close`). Proxies handle that by opening a new connection for the next request.",
            ]),
        ]),
        section("service", "Keep it running", vec![
            para("Any process manager works. A minimal systemd unit:"),
            code_block(Lang::Text, "/etc/systemd/system/my_app.service", SYSTEMD),
            bullets(&[
                "`LimitNOFILE` lets the binary hold its 1024 connections. The usual default of 1024 open files runs out first, and visitors then wait instead of getting a quick `503`.",
                "`EnvironmentFile` is where `OTTTTER_SECRET` goes, in a file only root can read. An empty `OTTTTER_SECRET=` line makes the server refuse to start.",
                "`StateDirectory` gives the service `/var/lib/my_app` to write to. Point anything your app stores at it with an absolute path.",
            ]),
        ]),
        section("updates", "Updating", vec![
            para("Run `otttter release` again, copy the new binary over the old one, and restart the service. `otttter release` replaces `build/my_app` with a fresh file, so a running copy is not changed underneath."),
        ]),
    ])
}
