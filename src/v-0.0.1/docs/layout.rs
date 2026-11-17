const PAGES: &[(&str, &str, &str, &str)] = &[
    ("Start here", "introduction", "/docs", "Introduction"),
    ("Start here", "getting-started", "/docs/getting-started", "Getting started"),
    ("Start here", "configuration", "/docs/configuration", "Configuration"),
    ("Build", "pages", "/docs/pages", "Pages"),
    ("Build", "interactive", "/docs/interactive", "Interactive pages"),
    ("Build", "interactive-demo", "/docs/interactive/demo", "Interactive demo"),
    ("Build", "layouts", "/docs/layouts", "Layouts"),
    ("Build", "metadata", "/docs/metadata", "Metadata"),
    ("Build", "routing", "/docs/routing", "Routing"),
    ("Build", "api-routes", "/docs/api-routes", "API routes"),
    ("Build", "middleware", "/docs/middleware", "Middleware"),
    ("Build", "navigation", "/docs/navigation", "Navigation"),
    ("Ship", "security", "/docs/security", "Security"),
    ("Ship", "sessions", "/docs/sessions", "Sessions and tokens"),
    ("Ship", "deployment", "/docs/deployment", "Deployment"),
];

const VERSIONS: &[(&str, &str)] = &[(DOCS_VERSION, "Latest")];

pub fn metadata() -> Metadata {
    Metadata::new().title("OTTTTER docs").description("The OTTTTER documentation: pages, layouts, routing, API routes, middleware, navigation, security and deployment.")
}

pub fn layout(children: Node) -> Node {
    div![id: "page-docs", class: format!("group/docs flex flex-col gap-10 {PAD} pt-10 pb-8 lg:grid lg:grid-cols-[15rem_minmax(0,1fr)] lg:gap-14 lg:pt-14 2xl:grid-cols-[17rem_minmax(0,1fr)] 2xl:gap-20"),
        nav![aria-label: "Documentation",
            div![class: "rounded-3xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.03] p-4 backdrop-blur lg:sticky lg:top-28 lg:max-h-[calc(100vh-8rem)] lg:overflow-y-auto lg:border-0 lg:bg-transparent lg:dark:bg-transparent lg:-m-2 lg:p-2 lg:backdrop-blur-none",
                versions(),
                sidebar(),
            ],
        ],
        div![class: "min-w-0",
            children,
            pager(),
        ],
    ]
}

fn versions() -> Node {
    let line = "border-stone-900/10 dark:border-white/10";
    details![class: "group/version relative mb-6",
        summary![aria-label: format!("Documentation version: {DOCS_VERSION}. Choose another version"), class: format!("flex cursor-pointer list-none items-center justify-between gap-3 rounded-xl border {line} bg-white/80 px-3 py-2 text-sm text-stone-700 transition hover:border-orange-400/50 dark:bg-white/[0.04] dark:text-stone-300 [&::-webkit-details-marker]:hidden {FOCUS}"),
            span![class: "flex items-baseline gap-2",
                span![class: "text-xs font-semibold uppercase tracking-[0.2em] text-stone-600 dark:text-stone-400", "Version"],
                span![class: "font-mono font-semibold text-stone-950 dark:text-white", format!("v{DOCS_VERSION}")],
            ],
            span![aria-hidden: true, class: "text-orange-500 transition group-open/version:rotate-180", "▾"],
        ],
        ul![class: format!("absolute inset-x-0 top-full z-10 mt-2 rounded-xl border {line} bg-white p-1 shadow-[0_20px_50px_-20px_rgba(124,45,18,0.45)] dark:bg-[#140e0a]"),
            VERSIONS.iter().map(|(version, note)| li![
                a![href: format!("/v-{version}/docs"), aria-current: (*version == DOCS_VERSION).then_some("true"), class: format!("flex items-center justify-between gap-3 rounded-lg px-3 py-2 text-sm text-stone-700 transition hover:bg-stone-900/[0.05] aria-[current]:bg-orange-500/10 aria-[current]:font-semibold aria-[current]:text-orange-800 dark:text-stone-300 dark:hover:bg-white/[0.06] dark:aria-[current]:text-orange-200 {FOCUS}"),
                    span![class: "font-mono", format!("v{version}")],
                    span![class: "text-xs text-stone-600 dark:text-stone-400", *note],
                ],
            ]).collect::<Vec<Node>>(),
        ],
    ]
}

fn groups() -> Vec<&'static str> {
    let mut seen: Vec<&'static str> = Vec::new();
    for &(group, ..) in PAGES {
        if !seen.contains(&group) {
            seen.push(group);
        }
    }
    seen
}

fn sidebar() -> Node {
    div![class: "grid grid-cols-2 gap-x-4 gap-y-6 sm:grid-cols-3 lg:grid-cols-1",
        groups().into_iter().map(|group| {
            let id = format!("docs-group-{}", group.to_lowercase().replace(' ', "-"));
            div![
                p![id: id.clone(), class: "px-3 text-xs font-semibold uppercase tracking-[0.2em] text-stone-600 dark:text-stone-400", group],
                ul![aria-labelledby: id, class: "mt-2 space-y-0.5",
                    PAGES.iter().filter(|(g, ..)| *g == group).map(|(_, slug, href, title)| li![sidebar_link(slug, href, title)]).collect::<Vec<Node>>(),
                ],
            ]
        }).collect::<Vec<Node>>(),
    ]
}

fn sidebar_link(slug: &str, href: &str, title: &str) -> Node {
    let here = format!("group-has-[#doc-{slug}]/docs");
    a![href: to(href), class: format!("block rounded-xl border border-transparent px-3 py-1.5 text-sm text-stone-600 dark:text-stone-400 transition hover:bg-stone-900/[0.05] dark:hover:bg-white/[0.05] hover:text-stone-950 dark:hover:text-white {here}:border-orange-400/30 {here}:bg-orange-500/10 {here}:font-semibold {here}:text-orange-800 dark:{here}:text-orange-200 {FOCUS}"), title]
}

fn pager() -> Node {
    (0..PAGES.len()).map(|i| {
        let (_, slug, ..) = PAGES[i];
        let previous = i.checked_sub(1).map(|j| pager_link(PAGES[j], "Previous", false));
        let next = PAGES.get(i + 1).map(|page| pager_link(*page, "Next", true));
        nav![aria-label: "Previous and next page", class: format!("mt-20 hidden grid-cols-1 gap-4 border-t border-stone-900/10 dark:border-white/10 pt-10 sm:grid-cols-2 group-has-[#doc-{slug}]/docs:grid"),
            previous,
            next,
        ]
    }).collect()
}

fn pager_link(page: (&str, &str, &str, &str), label: &str, forward: bool) -> Node {
    let (_, _, href, title) = page;
    let align = if forward { "sm:col-start-2 sm:text-right" } else { "" };
    a![href: to(href), class: format!("group block rounded-2xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.03] px-5 py-4 transition hover:border-orange-400/40 dark:hover:border-orange-400/40 hover:bg-orange-500/[0.07] dark:hover:bg-orange-500/[0.07] {align} {FOCUS}"),
        span![class: "block text-xs font-semibold uppercase tracking-[0.2em] text-stone-600 dark:text-stone-400", label],
        span![class: "mt-1 block font-semibold text-stone-950 dark:text-white group-hover:text-orange-700 dark:group-hover:text-orange-200", if forward { format!("{title} →") } else { format!("← {title}") }],
    ]
}
