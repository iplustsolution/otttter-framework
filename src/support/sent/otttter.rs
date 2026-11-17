pub fn metadata() -> Metadata {
    Metadata::new().title("Ticket sent · OTTTTER").description("Your support ticket was received.")
}

pub fn page() -> Node {
    div![id: "page-support", class: format!("{PAD} py-24 text-center *:mx-auto sm:py-32"),
        h1![class: H1,"Thank you. ", accent("It’s in.")],
        lead("Your ticket was stored and will be answered by email, at the address you gave."),
        div![class: "mt-10 flex flex-wrap justify-center gap-3",
            button("/docs", "Read the docs", true),
            button("/support", "Send another ticket", false),
        ],
    ]
}
