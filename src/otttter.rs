pub fn metadata() -> Metadata {
    Metadata::new()
        .title("otttter-framework")
        .description("Built with otttter: one Rust file, Tailwind for style, and a single command to ship.")
        .icon("/logo.png")
        .theme_color("#f97316")
        .open_graph(OpenGraph::new().site_name("otttter-framework").image(Image::new("/logo.png").alt("otttter-framework")))
        .twitter(Twitter::new().card("summary"))
}

pub fn page() -> Node {
    main![class: "relative min-h-screen overflow-hidden bg-zinc-50 font-sans text-zinc-700 antialiased selection:bg-orange-500/20 dark:bg-[#09090b] dark:text-zinc-200 dark:selection:bg-orange-500/30 dark:selection:text-white",
        backdrop(),
        div![class: "relative mx-auto max-w-6xl px-6",
            hero(),
            footer(),
        ],
    ]
}

fn backdrop() -> Node {
    div![class: "pointer-events-none absolute inset-0", aria-hidden: true,
        div![class: "absolute -top-64 left-1/2 h-[40rem] w-[64rem] -translate-x-1/2 rounded-full bg-orange-400/[0.125] blur-[160px] dark:bg-orange-500/[0.125]"],
        div![class: "absolute top-32 left-[15%] h-80 w-80 animate-pulse rounded-full bg-amber-300/15 blur-[120px] dark:bg-amber-400/5"],
        div![class: "absolute top-[55%] right-[-10%] h-[28rem] w-[28rem] rounded-full bg-rose-300/10 blur-[160px] dark:bg-rose-500/5"],
        div![class: "absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-orange-500/25 to-transparent dark:via-orange-400/30"],
    ]
}

fn hero() -> Node {
    section![class: "flex min-h-screen flex-col items-center justify-center pt-16 pb-[calc(4rem+20vh)] text-center",
        div![class: "group relative mb-10",
            div![class: "absolute -inset-8 rounded-[3rem] bg-gradient-to-br from-orange-400/50 via-amber-300/30 to-rose-400/30 opacity-70 blur-3xl transition duration-700 group-hover:opacity-100 dark:from-orange-500/60 dark:via-amber-400/30 dark:to-rose-500/40"],
            div![class: "relative rounded-[2rem] bg-gradient-to-b from-white to-orange-100 p-px shadow-2xl shadow-orange-500/20 dark:from-white/40 dark:to-white/5 dark:shadow-orange-500/30",
                img![src: "/logo.png", alt: "otttter", width: 128, height: 128, class: "size-28 rounded-[calc(2rem-1px)] bg-white transition duration-500 group-hover:-rotate-6 group-hover:scale-105 sm:size-32"],
            ],
        ],
        h1![class: "max-w-4xl text-5xl font-semibold tracking-[-0.04em] sm:text-7xl",
            span![class: "bg-gradient-to-b from-zinc-900 to-zinc-600 bg-clip-text text-transparent dark:from-white dark:to-zinc-400", "Welcome to "],
            span![class: "bg-gradient-to-r from-orange-500 via-amber-500 to-orange-600 bg-clip-text text-transparent dark:from-orange-300 dark:via-amber-200 dark:to-orange-500", "otttter-framework"],
        ],
        p![class: "mt-6 max-w-xl text-lg leading-relaxed text-zinc-600 dark:text-zinc-400",
            "Your app is live and reloads as you type. One Rust file, Tailwind for style, and a single command to ship."
        ],
        div![class: "mt-10 flex flex-col items-center gap-3 sm:flex-row",
            a![href: "https://otttter.com/", target: "_blank", rel: "noopener", class: "group relative inline-flex items-center gap-2 overflow-hidden rounded-full bg-gradient-to-b from-orange-400 to-orange-600 px-6 py-3 text-sm font-semibold text-white shadow-lg shadow-orange-500/30 ring-1 ring-orange-300/50 transition hover:shadow-orange-500/50 hover:brightness-110",
                span![class: "absolute inset-x-0 top-0 h-1/2 bg-gradient-to-b from-white/30 to-transparent"],
                span![class: "absolute inset-y-0 -left-1/2 w-1/3 -skew-x-12 bg-white/30 blur-md transition-all duration-700 group-hover:left-[120%]"],
                span![class: "relative", "Read the docs"],
                span![class: "relative transition group-hover:translate-x-0.5", "→"],
            ],
            a![href: "https://www.instagram.com/pjp1137", target: "_blank", rel: "noopener", class: "inline-flex items-center gap-2 rounded-full border border-black/10 bg-white/70 px-6 py-3 text-sm font-medium text-zinc-800 shadow-sm backdrop-blur transition hover:border-black/20 hover:bg-white dark:border-white/10 dark:bg-white/[0.04] dark:text-zinc-200 dark:shadow-[inset_0_1px_0_rgba(255,255,255,0.08)] dark:hover:border-white/20 dark:hover:bg-white/[0.08]",
                "Follow updates",
            ],
        ],
    ]
}

fn footer() -> Node {
    footer![class: "absolute inset-x-6 bottom-0 flex flex-col items-center justify-between gap-4 border-t border-black/5 py-8 text-xs text-zinc-500 sm:flex-row dark:border-white/5",
        p![
            "Crafted with ",
            a![href: "https://otttter.com/", target: "_blank", rel: "noopener", class: "font-semibold text-orange-600 transition hover:text-orange-500 dark:text-orange-400 dark:hover:text-orange-300", "otttter"],
            ", the framework developers fall in love with.",
        ],
        div![class: "flex items-center gap-5",
            a![href: "https://www.instagram.com/pjp1137", target: "_blank", rel: "noopener", class: "transition hover:text-zinc-900 dark:hover:text-white", "Instagram"],
            a![href: "https://www.facebook.com/vijayji1137", target: "_blank", rel: "noopener", class: "transition hover:text-zinc-900 dark:hover:text-white", "Facebook"],
        ],
    ]
}
