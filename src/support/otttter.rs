const FIELD: &str = "mt-2 block w-full rounded-xl border border-stone-900/10 dark:border-white/15 bg-white dark:bg-black/30 px-4 py-3 text-stone-950 dark:text-white placeholder:text-stone-500 transition focus:border-orange-400 dark:focus:border-orange-400 focus:outline-2 focus:outline-offset-0 focus:outline-orange-400/40";
const LABEL: &str = "block text-sm font-medium text-stone-700 dark:text-stone-200";

const TOPICS: &[(&str, &str, &str, &str)] = &[
    ("access", "Access request", "Get the OTTTTER files", "OTTTTER is distributed to verified developers. Tell us who you are and what you are building, choose Access request, and we will reply by email."),
    ("sponsor", "Sponsorship", "Become a sponsor", "Sponsorship funds maintenance and security work on OTTTTER. Sponsor on [GitHub Sponsors](https://github.com/sponsors/iplustsolution), or choose Sponsorship in the form to talk to us first."),
    ("bug", "Bug report", "Report a bug", "Say what you did, what you expected and what happened, and include the version from otttter --version."),
    ("question", "Question", "Ask a question", "Anything about OTTTTER or this website that the docs do not answer."),
];

pub fn metadata() -> Metadata {
    Metadata::new().title("Support · OTTTTER").description("Send a ticket to the OTTTTER team: bug reports, access requests for the OTTTTER files, sponsorship and questions.")
}

pub fn page() -> Node {
    div![id: "page-support", class: format!("{PAD} pt-16 pb-8 sm:pt-24"),
        header![class: "text-center *:mx-auto",
            h1![class: H1, "One form for ", accent("everything.")],
            lead("Bug reports, access to the OTTTTER files, sponsorship and questions all arrive as tickets through the form on this page. Bugs are reported here, not on a public tracker."),
        ],
        div![class: "mt-14 grid gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)] 2xl:gap-14 min-[1920px]:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]",
            div![class: "grid content-start gap-4 sm:grid-cols-2",
                TOPICS.iter().map(|(id, _, heading, text)| section![id: *id, aria-labelledby: format!("{id}-title"), class: "scroll-mt-28 rounded-3xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.035] p-6 backdrop-blur",
                    h2![id: format!("{id}-title"), class: "text-lg font-semibold text-stone-950 dark:text-white", rich(heading)],
                    p![class: "mt-2 text-sm leading-6 text-stone-600 dark:text-stone-400", rich(text)],
                ]).collect::<Vec<Node>>(),
                div![class: format!("relative overflow-hidden rounded-3xl {CREAM} p-6 sm:col-span-2"),
                    div![class: "grid items-center gap-4 sm:grid-cols-[1fr_9rem]",
                        div![
                            p![class: "text-xs font-semibold uppercase tracking-[0.2em] text-orange-800", "What happens next"],
                            p![class: "mt-2 text-sm leading-6 text-stone-800", rich("Your ticket is stored on the OTTTTER server and answered by email. The form keeps nothing except what you type and the time it arrived.")],
                        ],
                        art("/art/otttter.avif", "A small otter sitting with its paws on its cheeks, smiling", (576, 576), true, "mx-auto h-auto w-36"),
                    ],
                ],
            ],
            form![method: "post", action: "/api/tickets", class: "relative rounded-[2rem] border border-stone-900/10 dark:border-white/10 bg-gradient-to-b from-white/80 dark:from-white/[0.06] to-white/60 dark:to-white/[0.02] p-6 shadow-[0_40px_120px_-50px_rgba(249,115,22,0.55)] backdrop-blur-xl sm:p-8",
                h2![class: "text-2xl font-semibold tracking-tight text-stone-950 dark:text-white", "Send a ticket"],
                div![class: "mt-6 grid gap-5 sm:grid-cols-2",
                    div![
                        label![for: "ticket-name", class: LABEL, "Name"],
                        input![id: "ticket-name", name: "name", type: "text", required: true, maxlength: 80, autocomplete: "name", class: FIELD],
                    ],
                    div![
                        label![for: "ticket-email", class: LABEL, "Email"],
                        input![id: "ticket-email", name: "email", type: "email", required: true, maxlength: 120, autocomplete: "email", class: FIELD],
                    ],
                    div![
                        label![for: "ticket-topic", class: LABEL, "Topic"],
                        select![id: "ticket-topic", name: "topic", required: true, class: FIELD,
                            TOPICS.iter().map(|(value, name, ..)| option![value: *value, *name]).collect::<Vec<Node>>(),
                        ],
                    ],
                    div![
                        label![for: "ticket-version", class: LABEL, brand(), " version ", span![class: "font-normal text-stone-600 dark:text-stone-400", "(optional)"]],
                        input![id: "ticket-version", name: "version", type: "text", maxlength: 40, placeholder: "0.1.0", autocomplete: "off", class: FIELD],
                    ],
                    div![class: "sm:col-span-2",
                        label![for: "ticket-details", class: LABEL, "Details"],
                        textarea![id: "ticket-details", name: "details", required: true, minlength: 10, maxlength: 4000, rows: 7, class: FIELD],
                    ],
                    div![aria-hidden: true, class: "sr-only",
                        label![for: "ticket-website", "Leave this field empty"],
                        input![id: "ticket-website", name: "website", type: "text", tabindex: "-1", autocomplete: "off", aria-hidden: true],
                    ],
                ],
                p![class: "mt-5 text-sm leading-6 text-stone-600 dark:text-stone-400", rich("What you send is stored to answer your ticket and for nothing else. See the [privacy policy](/privacy).")],
                button![type: "submit", class: format!("mt-6 inline-flex w-full items-center justify-center gap-2 rounded-full bg-gradient-to-b from-orange-400 to-orange-600 px-6 py-3.5 text-sm font-semibold text-stone-950 shadow-[0_14px_40px_-12px_rgba(249,115,22,0.85)] ring-1 ring-orange-300/60 transition hover:from-orange-300 hover:to-orange-500 sm:w-auto {FOCUS}"), "Send ticket", span![aria-hidden: true, "→"]],
            ],
        ],
    ]
}
