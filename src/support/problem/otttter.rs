pub fn metadata() -> Metadata {
    Metadata::new().title("Ticket not sent · OTTTTER").description("Your support ticket could not be stored.")
}

pub fn page() -> Node {
    div![id: "page-support", class: format!("{PAD} py-24 text-center *:mx-auto sm:py-32"),
        h1![class: H1,"That did not ", accent("go through.")],
        lead("Nothing was stored. Please check the form and send it again: a name of up to 80 characters, a valid email address, one of the topics, a version of up to 40 characters, and details between 10 and 4000 characters, without special control characters."),
        div![class: "mt-10 flex flex-wrap justify-center gap-3",
            button("/support", "Back to the form", true),
            button("/docs", "Read the docs", false),
        ],
    ]
}
