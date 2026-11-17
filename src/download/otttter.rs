const FILES: &[(&str, &str, &str)] = &[
    ("macOS", "Apple Silicon or Intel", "otttter-macos"),
    ("Linux", "x86_64, any distribution", "otttter-linux-x86_64"),
    ("Windows", "64-bit", "otttter-windows-x86_64.exe"),
];

pub fn metadata() -> Metadata {
    Metadata::new().title("Download · OTTTTER").description("OTTTTER is one program file for macOS, Linux or Windows, published with SHA-256 checksums for verified developers.")
}

pub fn page() -> Node {
    div![id: "page-download",
        section![aria-labelledby: "download-title", class: format!("relative {PAD} pt-16 pb-12 text-center *:mx-auto sm:pt-24"),
            h1![id: "download-title", class: H1, "One program. ", accent("Three platforms.")],
            lead("OTTTTER is a single file for your computer: no installer, nothing to clone and nothing to compile first. The files are for verified developers, and access is requested through the support form."),
            div![class: "mt-9 flex flex-wrap justify-center gap-3",
                button("/support#access", "Request access", true),
                button("/docs/getting-started#download", "Read the full guide", false),
            ],
        ],
        section![aria-labelledby: "files-title", class: format!("{PAD} py-16"),
            h2![id: "files-title", class: "text-xs font-semibold uppercase tracking-[0.2em] text-stone-600 dark:text-stone-400", "The three files"],
            ul![class: "mt-6 grid gap-4 md:grid-cols-3",
                FILES.iter().map(|(system, detail, file)| li![class: "relative overflow-hidden rounded-3xl border border-stone-900/10 dark:border-white/10 bg-white/70 dark:bg-white/[0.035] p-6 backdrop-blur",
                    div![aria-hidden: true, class: "absolute -right-10 -top-10 size-32 rounded-full bg-orange-500/15 blur-2xl"],
                    p![class: "relative text-2xl font-semibold text-stone-950 dark:text-white", *system],
                    p![class: "relative mt-1 text-sm text-stone-600 dark:text-stone-400", *detail],
                    p![class: "relative mt-6 inline-block rounded-xl border border-stone-900/10 dark:border-white/10 bg-white dark:bg-black/30 px-3 py-2 font-mono text-sm text-orange-700 dark:text-amber-200", *file],
                ]).collect::<Vec<Node>>(),
            ],
            p![class: "mt-6 max-w-[75ch] text-stone-600 dark:text-stone-400", rich("There is no public download link. Verified developers receive the files after an [access request](/support#access). Each release is published with a `SHA256SUMS` file next to the three programs.")],
        ],
        section![aria-labelledby: "verify-title", class: format!("{PAD} py-16"),
            div![class: "grid gap-10 xl:grid-cols-2 2xl:gap-16",
                div![
                    h2![id: "verify-title", class: "text-3xl font-semibold tracking-tight text-stone-950 dark:text-white", "Check the SHA-256"],
                    para("Before you run a download, compare its checksum with the line for your file in `SHA256SUMS`. If they differ, do not run it."),
                    code_block(Lang::Shell, "macOS and Linux", "shasum -a 256 otttter-macos\nshasum -a 256 otttter-linux-x86_64"),
                    code_block(Lang::Shell, "Windows PowerShell", "Get-FileHash -Algorithm SHA256 .\\otttter-windows-x86_64.exe"),
                ],
                div![
                    h2![class: "text-3xl font-semibold tracking-tight text-stone-950 dark:text-white", "Set it up"],
                    para("Run the file once with `setup`. It copies itself to `.otttter/bin` in your home folder as `otttter` and puts that folder on your `PATH`."),
                    code_block(Lang::Shell, "macOS", "chmod +x otttter-macos\nxattr -d com.apple.quarantine otttter-macos\n./otttter-macos setup"),
                    code_block(Lang::Shell, "Linux", "chmod +x otttter-linux-x86_64\n./otttter-linux-x86_64 setup"),
                    code_block(Lang::Shell, "Windows PowerShell", ".\\otttter-windows-x86_64.exe setup"),
                    para("Then open a new terminal and run `otttter new my_app`. [Getting started](/docs/getting-started) explains every step, the `--no-path` option, and why the files are not signed yet."),
                ],
            ],
        ],
    ]
}
