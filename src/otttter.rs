const TRUST: &[&str] = &["Strict HTTP parser", "Signed session tokens", "Cookie allow-list", "Host allow-list", "Content-Security-Policy", "One self-contained binary", "No JavaScript to write"];

const WORD: &str = "col-start-1 row-start-1 text-[19cqw] font-black leading-none tracking-[0.01em]";

const MORE: &[(&str, &str, &str, &str)] = &[
    ("Built ahead, or per request", "Pages are rendered at build time. A page that reads the request is rendered on every request, automatically.", "/docs/pages#per-request", "How it decides"),
    ("Interactive pages in Rust", "State and event handlers written in Rust, compiled to WebAssembly. No JavaScript to write.", "/docs/interactive/demo", "Try the live demo"),
    ("Only the change travels", "An in-site link sends just the part of the page that changed. Layouts stay in the browser.", "/docs/navigation", "Navigation"),
    ("One binary to deploy", "Pages, CSS, public files, API routes and middleware in one file. Nothing is read from disk.", "/docs/deployment", "Deployment"),
];

const MAINTENANCE: &[(&str, &str)] = &[
    ("Tested on three systems", "Every change is linted, with warnings treated as errors, and tested on Linux, macOS and Windows before a build is published."),
    ("Published with checksums", "Builds are published for macOS, Linux and Windows, each with a SHA-256 checksum you can compare before running it."),
    ("Private source, published builds", "The framework source is private. OTTTTER is distributed only as builds."),
    ("One place for bugs", "Bugs are reported through the [ticket form](/support) on this site, not on a public tracker."),
];

pub fn metadata() -> Metadata {
    Metadata::new()
        .title("OTTTTER · Rust websites, secure by default")
        .description("OTTTTER is a Rust web framework with security on by default: one Rust file per page, folders as URLs, and the whole site in one binary.")
}

pub fn page() -> Node {
    div![
        hero(),
        trust(),
        security(),
        more(),
        maintenance(),
        maker(),
        closing(),
    ]
}

fn hero() -> Node {
    section![aria-labelledby: "hero-title", class: format!("@container relative isolate overflow-hidden {PAD} pt-[max(2.25rem,5.25cqw)] pb-24 text-center sm:pb-32"),
        div![aria-hidden: true, class: "pointer-events-none absolute inset-x-[-20%] bottom-0 -z-20 h-[46%] origin-bottom [background-image:linear-gradient(rgba(251,146,60,0.28)_1px,transparent_1px),linear-gradient(90deg,rgba(251,146,60,0.28)_1px,transparent_1px)] [background-size:4.5rem_4.5rem] [mask-image:radial-gradient(55%_95%_at_50%_100%,black,transparent)] [transform:perspective(42rem)_rotateX(64deg)]"],
        div![aria-hidden: true, class: "pointer-events-none absolute left-1/2 top-[18%] -z-20 h-[30cqw] w-[80cqw] -translate-x-1/2 rounded-full bg-[radial-gradient(50%_50%_at_50%_50%,rgba(249,115,22,0.55),rgba(249,115,22,0.12)_60%,transparent_75%)] opacity-60 blur-3xl dark:opacity-100"],
        h1![id: "hero-title",
            span![class: "block text-[clamp(1.5rem,3cqw,3.5rem)] font-semibold leading-tight tracking-[0.06em] text-stone-950 dark:text-white", "Welcome to"],
            span![class: "relative mt-[2.5cqw] grid place-items-center",
                img![src: "/art/mark.webp", alt: "", width: 697, height: 900, fetchpriority: "high", class: "absolute bottom-[58%] right-[7%] -z-10 h-auto w-[max(13cqw,4.5rem)] rotate-6 drop-shadow-[0_20px_40px_rgba(249,115,22,0.6)]"],
                span![aria-hidden: true, class: format!("{WORD} text-[#9a3412] [text-shadow:0_0.012em_0_#8f2f10,0_0.024em_0_#84290e,0_0.036em_0_#78240c,0_0.048em_0_#6c1f0a,0_0.06em_0_#5e1a08,0_0.072em_0_#4f1506,0_0.13em_0.1em_rgba(124,45,18,0.45),0_0_0.9em_rgba(249,115,22,0.6)] dark:[text-shadow:0_0.012em_0_#8f2f10,0_0.024em_0_#84290e,0_0.036em_0_#78240c,0_0.048em_0_#6c1f0a,0_0.06em_0_#5e1a08,0_0.072em_0_#4f1506,0_0.13em_0.1em_rgba(0,0,0,0.7),0_0_0.9em_rgba(249,115,22,0.6)]"), "OTTTTER"],
                span![class: format!("{WORD} bg-gradient-to-b from-amber-200 via-amber-400 to-orange-500 bg-clip-text text-transparent dark:from-white dark:via-amber-300"), "OTTTTER"],
            ],
        ],
        p![class: "mt-[max(2.5rem,5cqw)] text-[clamp(1.5rem,3cqw,3.5rem)] font-semibold leading-tight tracking-[-0.03em] text-stone-950 dark:text-white", "Rust websites, ", accent("secure by default.")],
        p![class: "mx-auto mt-5 max-w-[56ch] text-lg leading-8 text-stone-700 dark:text-stone-300 sm:text-xl sm:leading-9",
            "Every page is one Rust file, every folder is a URL, and the whole site ships as one binary with its defences already on."
        ],
        div![class: "mt-10 flex flex-wrap items-center justify-center gap-3",
            button("/docs/getting-started", "Get started", true),
            button("/download", "Download", false),
        ],
    ]
}

fn trust() -> Node {
    div![class: format!("border-y border-stone-900/10 bg-white/60 dark:border-white/10 dark:bg-white/[0.02] {PAD} py-5"),
        ul![aria-label: "Included in every OTTTTER app", class: "flex flex-wrap items-center justify-center gap-x-6 gap-y-3 text-sm font-medium text-stone-700 dark:text-stone-300 2xl:justify-between",
            TRUST.iter().map(|point| li![class: "flex items-center gap-2.5", span![aria-hidden: true, class: "text-orange-400", "✦"], *point]).collect::<Vec<Node>>(),
        ],
    ]
}

fn tile(class: &str, heading: &str, text: &str, extra: Node) -> Node {
    li![class: format!("relative flex flex-col overflow-hidden rounded-3xl p-7 sm:p-8 {class}"),
        h3![class: "text-xl font-semibold tracking-tight", heading],
        p![class: "mt-3 max-w-[48ch] text-[0.95rem] leading-7 opacity-85", rich(text)],
        extra,
    ]
}

fn chips(items: &[&str], class: &str) -> Node {
    div![class: "mt-auto flex flex-col items-start gap-1.5 pt-6", items.iter().map(|item| code![class: format!("rounded-md px-2.5 py-1.5 font-mono text-xs {class}"), *item]).collect::<Vec<Node>>()]
}

fn security() -> Node {
    let dark = format!("{GLASS} text-stone-950 dark:text-white");
    band("security", vec![
        div![class: "flex flex-wrap items-end justify-between gap-6",
            title("security", "Safe before you write ", "a single line."),
            link("/docs/security", "Everything that is on by default →"),
        ],
        lead("These protections are part of every OTTTTER app. There is nothing to install and nothing to switch on, except the two allow-lists you fill in with your own names."),
        ul![class: "mt-14 grid auto-rows-[minmax(13rem,auto)] gap-4 lg:grid-cols-3 2xl:gap-5",
            tile(&dark, "Signed session tokens", "Each browser gets two cookies signed with HMAC-SHA256. An in-site navigation is answered only when its token matches the session. Over HTTPS the cookies carry the __Host- prefix, so no other subdomain can overwrite them.", chips(&["__Host-otttter-session", "__Host-otttter-token"], "bg-emerald-500/10 text-emerald-800 dark:bg-emerald-400/10 dark:text-emerald-200")),
            tile(&dark, "Middleware you cannot bypass", "It guards pages, navigations, API routes and public files under its folder. If it panics, the request gets a 500 and nothing passes.", chips(&["fails closed"], "bg-amber-500/15 text-amber-800 dark:bg-amber-400/10 dark:text-amber-200")),
            tile(CREAM, "Cookie and host allow-lists", "Only the cookies you list reach your code. With hosts set, any other host name gets 421 and nothing runs.", chips(&["cookies = [\"session\"]", "hosts = [\"example.com\"]"], "bg-white/70 text-orange-900 ring-1 ring-orange-900/10")),
        ],
    ])
}

fn more() -> Node {
    section![aria-label: "More of OTTTTER", class: format!("{PAD} pb-10"),
        ul![class: "grid gap-4 sm:grid-cols-2 xl:grid-cols-4",
            MORE.iter().map(|(name, text, href, label)| li![class: "flex flex-col rounded-3xl border border-stone-900/10 bg-gradient-to-b from-white/80 to-white/30 p-6 dark:border-white/10 dark:from-white/[0.05] dark:to-transparent",
                h3![class: "text-lg font-semibold text-stone-950 dark:text-white", *name],
                p![class: "mt-2 flex-1 text-sm leading-6 text-stone-600 dark:text-stone-400", *text],
                p![class: "mt-5 text-sm", link(href, &format!("{label} →"))],
            ]).collect::<Vec<Node>>(),
        ],
    ]
}

fn maintenance() -> Node {
    band("maintenance", vec![
        div![class: "grid items-center gap-12 lg:grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)] 2xl:gap-24",
            div![class: format!("relative order-last overflow-hidden rounded-[2.5rem] {CREAM} p-8 lg:order-first"),
                div![aria-hidden: true, class: "absolute -right-16 -top-16 size-64 rounded-full bg-orange-400/40 blur-3xl"],
                p![class: "relative font-medium text-orange-900", "Linux, macOS and Windows"],
                p![class: "relative mt-2 max-w-[18ch] text-3xl font-semibold tracking-tight text-stone-900", "The same checks, every time."],
                art("/art/install.avif", "An otter lying on a ledge, smiling, one paw hanging over the edge", (1254, 1254), true, "relative mx-auto mt-4 h-auto w-full max-w-sm"),
            ],
            div![
                title("maintenance", "Tested on every system ", "before it ships."),
                ul![class: "mt-10 grid gap-4 sm:grid-cols-2",
                    MAINTENANCE.iter().map(|(name, text)| li![class: format!("rounded-3xl {GLASS} p-6"),
                        h3![class: "font-semibold text-stone-950 dark:text-white", *name],
                        p![class: "mt-2 text-sm leading-6 text-stone-600 dark:text-stone-400", rich(text)],
                    ]).collect::<Vec<Node>>(),
                ],
            ],
        ],
    ])
}

fn maker() -> Node {
    section![id: "maker", aria-labelledby: "maker-title", class: format!("relative scroll-mt-24 {PAD} py-10 text-center sm:py-16"),
        div![aria-hidden: true, class: "pointer-events-none absolute left-1/2 top-1/2 -z-10 h-64 w-[min(60rem,90%)] -translate-x-1/2 -translate-y-1/2 rounded-full bg-orange-500/15 blur-3xl"],
        h2![id: "maker-title",
            span![class: "block text-lg font-medium text-stone-600 dark:text-stone-400 sm:text-xl", rich("OTTTTER is built and maintained by")],
            a![href: "https://www.iplust.in/", rel: "noopener", class: format!("mt-3 inline-block rounded-xl text-[clamp(2.4rem,6vw,6.5rem)] font-black leading-none tracking-[-0.03em] text-stone-950 transition hover:text-orange-800 dark:text-white dark:hover:text-orange-200 {FOCUS}"),
                "I Plus T ", accent("Solution"),
            ],
        ],
        p![class: "mt-6", a![href: "https://www.iplust.in/", rel: "noopener", class: format!("rounded font-mono text-sm text-stone-600 underline decoration-stone-900/20 underline-offset-4 transition hover:text-stone-950 dark:text-stone-400 dark:decoration-white/20 dark:hover:text-white {FOCUS}"), "www.iplust.in"]],
    ]
}

fn closing() -> Node {
    band("start", vec![
        div![class: "relative overflow-hidden rounded-[2.5rem] border border-stone-900/10 bg-gradient-to-br from-white via-[#fff3e4] to-[#ffe4c7] px-7 dark:border-white/10 dark:from-[#1d130d] dark:via-[#120c08] dark:to-[#0d0907] py-14 sm:px-12 lg:px-16",
            div![aria-hidden: true, class: "absolute -left-20 top-1/2 size-[30rem] -translate-y-1/2 rounded-full bg-orange-500/20 blur-3xl"],
            div![class: "relative grid items-center gap-12 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]",
                div![
                    title("start", "Your next site, ", "in Rust."),
                    lead("Set up the OTTTTER program, create an app, and see it running in your browser in a few commands."),
                    div![class: "mt-9 flex flex-wrap gap-3",
                        button("/docs/getting-started", "Get started", true),
                        button("/docs", "Read the docs", false),
                    ],
                ],
                div![class: format!("overflow-hidden rounded-[2rem] {CREAM} p-4 shadow-[0_40px_100px_-40px_rgba(249,115,22,0.6)] sm:p-6"),
                    art("/art/playground.avif", "The word OTTTTER in big orange letters, with seven otters climbing, waving and napping on them", (1400, 560), true, "h-auto w-full"),
                ],
            ],
        ],
    ])
}
