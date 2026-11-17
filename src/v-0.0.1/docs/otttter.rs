const MAP: &[(&str, &str, &str)] = &[
    ("/docs/getting-started", "Getting started", "Download and set up OTTTTER, create an app, run the development server, and read the project layout."),
    ("/docs/configuration", "Configuration", "Every key of otttter.toml, including the cookies your code may read and the host names the site answers for."),
    ("/docs/pages", "Pages", "Write HTML with tag macros, style it with Tailwind, share helpers, and learn when a page is built ahead or per request."),
    ("/docs/interactive", "Interactive pages", "Keep state and handle events in Rust; the page is compiled to WebAssembly and updates in place."),
    ("/docs/layouts", "Layouts", "Wrap pages in shared HTML, nest layouts by folder, and set default metadata."),
    ("/docs/metadata", "Metadata", "Every field of the Metadata builder: title, description, icons, Open Graph, Twitter cards and more."),
    ("/docs/routing", "Routing", "How folders become URLs, route groups, dynamic folders, and the names OTTTTER refuses."),
    ("/docs/api-routes", "API routes", "Answer HTTP methods from action.rs, read the request with macros, and return JSON or any response."),
    ("/docs/middleware", "Middleware", "Run code before every request in a folder, stop requests, and add headers."),
    ("/docs/navigation", "Navigation", "How in-site link clicks swap only the part of the page that changed."),
    ("/docs/security", "Security", "What is protected by default, and what you still do in front of the server."),
    ("/docs/sessions", "Sessions and request tokens", "The two signed cookies OTTTTER sets, and how in-site navigation requests are verified."),
    ("/docs/deployment", "Deployment", "Build the release binary, start it, and run it behind a reverse proxy."),
];

pub fn metadata() -> Metadata {
    Metadata::new().title("Introduction · OTTTTER docs").description("What OTTTTER is, how a request flows through an OTTTTER app, and a map of the documentation.")
}

pub fn page() -> Node {
    doc("introduction", "Introduction", "OTTTTER is a web framework for Rust. You write each page as a Rust file, put it in a folder whose path is its URL, style it with Tailwind classes, and ship the whole app as one binary.", vec![
        section("what-it-is", "What an OTTTTER app is", vec![
            para("An OTTTTER app is a folder with an `otttter.toml` and a `src/` folder. Inside `src/`, these file names mean something:"),
            table(&["File", "What it is"], &[
                &["`otttter.rs`", "A page. It exports `pub fn page() -> Node`, and its folder is its URL."],
                &["`layout.rs`", "HTML that wraps every page in its folder and below, with default metadata."],
                &["`action.rs`", "An API route. It exports one function per HTTP method it answers."],
                &["`middleware.rs`", "Code that runs before every request to a URL in its folder and below."],
                &["`src/shared.rs`", "Helpers available in every page, layout, API route and middleware. See [Pages](/docs/pages#shared)."],
            ]),
            para("Static files go in `public/` and are served at the same path: `public/logo.png` is `/logo.png`. Other `.rs` files in `src/` are not compiled."),
            para("OTTTTER is one downloaded program: `otttter setup` installs it once. After that you work with four commands: `otttter new` creates an app, `otttter dev` runs it with live reload, `otttter release` builds the binary, and `otttter start` runs that binary."),
        ]),
        section("request-flow", "How a request flows", vec![
            para("The release binary answers every request in the same order. The development server follows the same order, with its own files under `/__otttter/` instead of `/_o/`."),
            numbered(&[
                "**OTTTTER’s own files.** When `[security] hosts` is set, a request for any other host name gets `421` first. Then CSS files and the navigation module under `/_o/` are served straight away: they hold nothing private, so no middleware runs for them.",
                "**Request checks.** Cookies not listed in `otttter.toml` are removed. An in-site navigation request without a valid session token gets an empty `204`, and the browser loads the page normally. A `POST`, `PUT`, `PATCH` or `DELETE` that a browser sent from another website is refused with `403`, unless the API route opted in.",
                "**Middleware.** Every `middleware.rs` whose folder holds the URL runs, outermost first. Any of them can answer the request instead.",
                "**Page or file.** A page (`otttter.rs`) answers with its HTML, or only the changed part for an in-site navigation. Otherwise a file from `public/` is sent.",
                "**API route.** If no page or file matched, the `action.rs` for the URL runs the function for the request’s method.",
                "**Not found.** Nothing matched: the server answers `404`.",
            ]),
            para("Pages win over API routes: `src/users/new/otttter.rs` is served at `/users/new` even when `src/users/[id]/action.rs` also matches that URL."),
        ]),
        section("built-or-per-request", "Built ahead, or per request", vec![
            para("Most pages never change between visitors, so OTTTTER renders them once, when the app is built, and the binary sends the finished HTML. A page that reads the request, with `query!`, `param!`, `body!`, `headers!` or `cookie!` in its file or in one of its layouts, is rendered on every request instead. You do not mark pages either way: OTTTTER sees which macros the file uses."),
        ]),
        section("map", "Map of the docs", vec![
            ul![class: "mt-6 grid gap-3 sm:grid-cols-2 min-[1920px]:grid-cols-3",
                MAP.iter().map(|(href, name, text)| li![
                    a![href: to(href), class: format!("block h-full rounded-2xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.03] p-5 transition hover:border-orange-400/40 dark:hover:border-orange-400/40 hover:bg-orange-500/[0.06] dark:hover:bg-orange-500/[0.06] {FOCUS}"),
                        span![class: "block font-semibold text-stone-950 dark:text-white", *name],
                        span![class: "mt-1 block text-sm leading-6 text-stone-600 dark:text-stone-400", rich(text)],
                    ],
                ]).collect::<Vec<Node>>(),
            ],
        ]),
    ])
}
