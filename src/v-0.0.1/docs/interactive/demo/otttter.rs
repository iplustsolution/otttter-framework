pub fn metadata() -> Metadata {
    Metadata::new().title("Interactive demo · OTTTTER docs").description("A live OTTTTER page: a counter, a class that follows state and a greeting bound to a text field, written in Rust and running as WebAssembly.")
}

pub fn page() -> Node {
    let count = state(0);
    let name = state(String::new());
    let doubled = memo(count.get(), || count.get() * 2);
    let even = count.get() % 2 == 0;
    let greeting = if name.with(|text| text.trim().is_empty()) { "Hello, stranger.".to_string() } else { format!("Hello, {}.", name.with(|text| text.trim().to_string())) };
    let round = "inline-flex size-12 items-center justify-center rounded-full border border-stone-900/10 dark:border-white/15 bg-white/70 dark:bg-white/[0.06] text-xl font-semibold text-stone-950 dark:text-white transition hover:border-orange-300/60 dark:hover:border-orange-300/60 hover:bg-orange-500/20 dark:hover:bg-orange-500/20 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-300";
    doc("interactive-demo", "Interactive demo", "This page is one Rust file with state and event handlers. The server sent its first HTML; WebAssembly compiled from the same function now runs it in your browser.", vec![
        section("try-it", "Try it", vec![
            div![class: "mt-6 grid gap-5 lg:grid-cols-2",
                div![class: "relative overflow-hidden rounded-3xl border border-stone-900/10 dark:border-white/10 bg-gradient-to-br from-orange-500/25 via-orange-500/5 to-transparent p-7",
                    div![aria-hidden: true, class: "pointer-events-none absolute -right-16 -top-16 size-56 rounded-full bg-orange-500/30 blur-3xl"],
                    p![class: "relative text-xs font-semibold uppercase tracking-[0.2em] text-orange-700 dark:text-orange-200", "Counter"],
                    div![class: "relative mt-4 flex items-end gap-4",
                        span![id: "demo-count", aria-live: "polite", class: "font-mono text-7xl font-semibold tabular-nums text-stone-950 dark:text-white", count],
                        span![class: "pb-3 text-sm text-stone-700 dark:text-stone-300", "doubled: ", span![class: "font-mono tabular-nums text-orange-700 dark:text-amber-200", doubled]],
                    ],
                    div![class: "relative mt-7 flex flex-wrap items-center gap-3",
                        button![type: "button", aria-label: "Subtract one", class: round, onclick: move || count.update(|n| *n -= 1), "−"],
                        button![type: "button", aria-label: "Add one", class: round, onclick: move || count.update(|n| *n += 1), "+"],
                        button![type: "button", class: "ml-auto rounded-full px-4 py-2 text-sm font-medium text-stone-700 dark:text-stone-300 transition hover:bg-stone-900/10 dark:hover:bg-white/10 hover:text-stone-950 dark:hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-amber-300", onclick: move || count.set(0), "Reset"],
                    ],
                    div![class: "relative mt-7 flex items-center gap-3 text-sm",
                        span![class: if even { "rounded-full bg-amber-300 px-3 py-1 font-semibold text-stone-950" } else { "rounded-full bg-violet-400/20 px-3 py-1 font-semibold text-violet-700 dark:text-violet-200 ring-1 ring-violet-300/40" }, if even { "even" } else { "odd" }],
                        span![class: "text-stone-700 dark:text-stone-300", "The badge’s classes switch with the count."],
                    ],
                ],
                div![class: "rounded-3xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.035] p-7 backdrop-blur",
                    p![class: "text-xs font-semibold uppercase tracking-[0.2em] text-orange-700 dark:text-orange-200", "Greeting"],
                    label![for: "demo-name", class: "mt-4 block text-sm font-medium text-stone-700 dark:text-stone-300", "Your name"],
                    input![id: "demo-name", type: "text", autocomplete: "off", placeholder: "Type here", value: name, oninput: move |e: Event| name.set(e.value),
                        class: "mt-2 block w-full rounded-xl border border-stone-900/10 dark:border-white/15 bg-white dark:bg-black/30 px-4 py-3 text-stone-950 dark:text-white placeholder:text-stone-500 focus:border-orange-400 dark:focus:border-orange-400 focus:outline-2 focus:outline-orange-400/30"],
                    p![id: "demo-greeting", aria-live: "polite", class: "mt-7 text-3xl font-semibold tracking-tight text-stone-950 dark:text-white", greeting],
                    p![class: "mt-2 text-sm text-stone-600 dark:text-stone-400", "What you type stays in this tab. It is not sent anywhere."],
                ],
            ],
        ]),
        section("how", "How it works", vec![
            para("Each click or keystroke changes a `State`, the page function runs again in WebAssembly, and only the differences are applied: the number, the badge’s class, the greeting. State starts over when you leave this page. Read [how interactive pages work](/docs/interactive)."),
        ]),
    ])
}
