const NAV: &[(&str, &str, &str)] = &[
    ("/docs", "Docs", "page-docs"),
    ("/download", "Download", "page-download"),
    ("/support", "Support", "page-support"),
    (SPONSOR, "Sponsor", ""),
];

const FOOTER: &[(&str, &[(&str, &str)])] = &[
    ("Product", &[("/", "Overview"), ("/download", "Download"), ("/docs/interactive/demo", "Interactive demo")]),
    ("Docs", &[("/docs", "Introduction"), ("/docs/getting-started", "Getting started"), ("/docs/security", "Security"), ("/docs/deployment", "Deployment")]),
    ("Company", &[("/privacy", "Privacy"), ("/support", "Support"), (SPONSOR, "Sponsor")]),
];

const MARK: &str = "The OTTTTER logo: a small otter sitting with its paws on its cheeks, smiling";
const BAR: &str = "h-0.5 w-5 rounded-full bg-stone-900 transition duration-200 dark:bg-white";
const INK: &str = "text-stone-950 dark:text-white";
const SOFT: &str = "text-stone-700 dark:text-stone-300";
const MUTED: &str = "text-stone-600 dark:text-stone-400";
const LINE: &str = "border-stone-900/10 dark:border-white/10";
const HOVER: &str = "hover:bg-stone-900/[0.06] hover:text-stone-950 dark:hover:bg-white/[0.07] dark:hover:text-white";

pub fn metadata() -> Metadata {
    Metadata::new()
        .title("OTTTTER")
        .description("OTTTTER is a Rust web framework with security on by default: one Rust file per page, folders as URLs, and one binary to ship.")
        .application_name("OTTTTER")
        .color_scheme("light dark")
        .icon(Icon::new("/art/icon.png").sizes("256x256").kind("image/png"))
        .apple_icon("/art/icon.png")
        .open_graph(OpenGraph::new().site_name("OTTTTER").image(Image::new("/art/icon.png").size(256, 256).kind("image/png").alt(MARK)))
        .twitter(Twitter::new().card("summary"))
}

pub fn layout(children: Node) -> Node {
    div![class: format!("group/site motion-safe:[html:has(&)]:scroll-smooth relative isolate flex min-h-screen flex-col overflow-x-clip bg-[#fff8f0] min-[2400px]:[zoom:1.25] min-[3200px]:[zoom:1.55] font-sans {SOFT} antialiased selection:bg-orange-500/40 dark:bg-[#0d0907]"),
        div![aria-hidden: true, class: "pointer-events-none absolute inset-x-0 top-0 -z-10 h-[80rem] bg-[radial-gradient(60%_45%_at_78%_8%,rgba(249,115,22,0.22),transparent_70%),radial-gradient(45%_35%_at_8%_18%,rgba(245,158,11,0.10),transparent_70%)]"],
        a![href: "#content", class: "sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[60] focus:rounded-full focus:bg-orange-500 focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-stone-950", "Skip to content"],
        site_header(),
        main![id: "content", class: "flex-1", children],
        site_footer(),
    ]
}

fn current(marker: &str) -> String {
    if marker.is_empty() { String::new() } else { format!("group-has-[#{marker}]/site:bg-orange-500/15 group-has-[#{marker}]/site:text-orange-800 dark:group-has-[#{marker}]/site:text-orange-200") }
}

fn site_header() -> Node {
    header![class: format!("sticky top-0 z-50 pt-3 sm:pt-4 {PAD}"),
        div![class: format!("relative flex items-center justify-between gap-4 rounded-full border {LINE} bg-white/75 py-2 pl-3 pr-2 shadow-[0_18px_50px_-24px_rgba(124,45,18,0.45)] backdrop-blur-xl dark:bg-[#140e0a]/75 dark:shadow-[0_18px_50px_-24px_rgba(0,0,0,0.9)]"),
            a![href: "/", aria-label: "OTTTTER home", class: format!("flex shrink-0 items-center gap-2.5 rounded-full pr-2 {FOCUS}"),
                img![src: "/art/icon.png", alt: MARK, width: 40, height: 40, class: "size-10 drop-shadow-[0_4px_14px_rgba(249,115,22,0.45)] sm:size-11"],
                span![class: format!("text-lg tracking-[0.08em] {INK}"), brand()],
            ],
            nav![aria-label: "Main", class: "hidden md:block",
                ul![class: "flex items-center gap-1 text-sm font-medium",
                    NAV.iter().map(|(href, label, marker)| li![
                        a![href: to(href), class: format!("block rounded-full px-4 py-2 {SOFT} transition {HOVER} {} {FOCUS}", current(marker)), *label],
                    ]).collect::<Vec<Node>>(),
                ],
            ],
            details![class: "group/menu md:hidden",
                summary![aria-label: "Menu", class: format!("flex size-10 cursor-pointer list-none flex-col items-center justify-center gap-[5px] rounded-full border {LINE} bg-stone-900/[0.05] transition hover:bg-stone-900/10 dark:bg-white/[0.06] dark:hover:bg-white/[0.12] [&::-webkit-details-marker]:hidden {FOCUS}"),
                    span![aria-hidden: true, class: format!("{BAR} group-open/menu:translate-y-[7px] group-open/menu:rotate-45")],
                    span![aria-hidden: true, class: format!("{BAR} group-open/menu:opacity-0")],
                    span![aria-hidden: true, class: format!("{BAR} group-open/menu:-translate-y-[7px] group-open/menu:-rotate-45")],
                ],
                nav![aria-label: "Main", class: format!("absolute inset-x-0 top-full mt-3 rounded-3xl border {LINE} bg-white p-2 shadow-[0_30px_80px_-20px_rgba(124,45,18,0.5)] dark:bg-[#140e0a] dark:shadow-[0_30px_80px_-20px_rgba(0,0,0,0.95)]"),
                    ul![class: "text-base font-medium",
                        NAV.iter().map(|(href, label, marker)| li![
                            a![href: to(href), data-reload: true, class: format!("flex items-center justify-between rounded-2xl px-4 py-3.5 {SOFT} transition {HOVER} {} {FOCUS}", current(marker)), *label, span![aria-hidden: true, class: "text-orange-400", "→"]],
                        ]).collect::<Vec<Node>>(),
                    ],
                ],
            ],
        ],
    ]
}

fn site_footer() -> Node {
    footer![class: format!("@container relative isolate mt-24 overflow-hidden border-t {LINE} bg-[#fff1e0] dark:bg-[#0a0705] {PAD} pt-12 pb-10"),
        p![aria-hidden: true, class: "pointer-events-none absolute inset-x-0 bottom-0 -z-10 translate-y-[16%] select-none bg-gradient-to-b from-orange-500/30 via-orange-500/10 to-transparent dark:from-orange-400/25 bg-clip-text text-center text-[19cqw] font-black leading-none tracking-[0.02em] text-transparent", "OTTTTER"],
        div![class: "relative flex w-full flex-col gap-6 overflow-hidden rounded-3xl border border-orange-400/25 bg-gradient-to-r from-orange-500/25 via-orange-500/10 to-amber-400/5 p-6 backdrop-blur sm:flex-row sm:items-center sm:justify-between sm:p-8",
            div![
                p![class: format!("text-xl font-semibold tracking-tight {INK} sm:text-2xl"), rich("Keep OTTTTER maintained")],
                p![class: format!("mt-1.5 leading-7 {SOFT}"), "Sponsorship funds maintenance and security work."],
            ],
            a![href: SPONSOR, class: format!("inline-flex shrink-0 items-center justify-center gap-2 rounded-full bg-stone-950 px-6 py-3 text-sm font-semibold text-white transition hover:bg-stone-800 dark:bg-white dark:text-stone-950 dark:hover:bg-orange-50 {FOCUS}"), "Become a sponsor", span![aria-hidden: true, "→"]],
        ],
        div![class: "mt-14 grid gap-12 lg:grid-cols-[1.4fr_1fr_1fr_1fr] 2xl:gap-20",
            div![
                a![href: "/", aria-label: "OTTTTER home", class: format!("inline-flex items-center gap-3 rounded-full {FOCUS}"),
                    img![src: "/art/icon.png", alt: MARK, width: 48, height: 48, loading: "lazy", class: "size-14"],
                    span![class: format!("text-xl tracking-[0.08em] {INK}"), brand()],
                ],
                p![class: format!("mt-5 max-w-[42ch] text-sm leading-6 {MUTED}"),
                    rich("A Rust web framework with security on by default. This website is an OTTTTER app too: every page here is a Rust file in its own folder.")
                ],
            ],
            FOOTER.iter().map(|(heading, links)| div![
                h2![class: format!("text-sm font-semibold {INK}"), *heading],
                ul![class: "mt-5 space-y-3 text-sm",
                    links.iter().map(|(href, label)| li![a![href: to(href), class: format!("rounded {SOFT} transition hover:text-stone-950 dark:hover:text-white {FOCUS}"), *label]]).collect::<Vec<Node>>(),
                ],
            ]).collect::<Vec<Node>>(),
        ],
        p![class: format!("mt-16 border-t {LINE} pt-6 text-xs {MUTED}"), rich("Built with OTTTTER. No analytics, no advertising, no third-party requests.")],
    ]
}
