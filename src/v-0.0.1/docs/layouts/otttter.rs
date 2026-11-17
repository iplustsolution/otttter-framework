const ROOT: &str = r#"pub fn metadata() -> Metadata {
    Metadata::new()
        .title("my_app")
        .description("A site built with otttter.")
        .icon("/logo.png")
}

pub fn layout(children: Node) -> Node {
    div![class: "flex min-h-screen flex-col",
        header![class: "border-b px-6 py-4",
            nav![a![href: "/", "Home"], " · ", a![href: "/docs", "Docs"]],
        ],
        main![class: "flex-1", children],
        footer![class: "border-t px-6 py-4 text-sm", "Made with otttter"],
    ]
}"#;

const DOCS: &str = r#"pub fn layout(children: Node) -> Node {
    div![class: "mx-auto flex max-w-5xl gap-8 p-6",
        aside![class: "w-48 shrink-0",
            ul![
                li![a![href: "/docs", "Overview"]],
                li![a![href: "/docs/guide", "Guide"]],
            ],
        ],
        div![class: "min-w-0 flex-1", children],
    ]
}"#;

const NESTED: &str = r#"<div class="flex min-h-screen flex-col">        src/layout.rs
  <header>…</header>
  <main>
    <div class="mx-auto flex max-w-5xl gap-8 p-6">  src/docs/layout.rs
      <aside>…</aside>
      <div class="min-w-0 flex-1">
        <article>…</article>                    src/docs/guide/otttter.rs
      </div>
    </div>
  </main>
  <footer>…</footer>
</div>"#;

const ERROR: &str = r#"src/docs/layout.rs never puts `children` in what it returns, so the page /docs/guide cannot be shown inside it. Return `children` exactly once:

    pub fn layout(children: Node) -> Node {
        div![nav!["..."], children]
    }"#;

const PAGE_META: &str = r#"pub fn metadata() -> Metadata {
    Metadata::new().title("Guide · my_app")
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Layouts · OTTTTER docs").description("Wrap pages in shared HTML with layout.rs, nest layouts by folder, and set default metadata that pages inherit.")
}

pub fn page() -> Node {
    doc("layouts", "Layouts", "A `layout.rs` wraps every page in its folder and in every folder below it. Use it for headers, footers, sidebars and default metadata.", vec![
        section("layout-file", "The layout file", vec![
            para("A layout exports `pub fn layout(children: Node) -> Node`. `children` is the page, or the next layout down, and the function puts it somewhere in the HTML it returns. It may also export `pub fn metadata() -> Metadata`, the default metadata for every page inside it."),
            code_block(Lang::Rust, "src/layout.rs", ROOT),
        ]),
        section("nesting", "Nesting", vec![
            para("Layouts nest by folder, outermost first. A page at `src/docs/guide/otttter.rs` is wrapped by `src/docs/layout.rs`, and the result by `src/layout.rs`. A folder without a layout simply adds none."),
            code_block(Lang::Rust, "src/docs/layout.rs", DOCS),
            para("The page at `/docs/guide` then has this shape:"),
            code_block(Lang::Text, "HTML", NESTED),
            para("A layout inside a route group, such as `src/(auth)/layout.rs`, wraps only the pages inside that group. The group’s name is not part of their URLs, so `src/(auth)/login/otttter.rs` is still `/login`."),
        ]),
        section("children", "Use children exactly once", vec![
            para("OTTTTER checks every page against each of its layouts when it builds the app. A layout that leaves `children` out, or uses it twice, stops the build:"),
            code_block(Lang::Text, "otttter dev", ERROR),
            para("The check exists because in-site navigation replaces exactly the content of a layout’s `children`. Each layout’s `children` is rendered between two invisible markers; with zero or two of them, there would be nothing, or too much, to replace."),
        ]),
        section("metadata", "Metadata inheritance", vec![
            para("The metadata of a page is merged from the outermost layout in, then the page’s own: each field a later one sets replaces the earlier value, and every other field is kept. With the root layout above, this page keeps the description and the icon and changes only the title:"),
            code_block(Lang::Rust, "src/docs/guide/otttter.rs", PAGE_META),
            bullets(&[
                "A list field (icons, keywords, authors, theme colors, alternates, extra meta tags) is replaced as a whole, never mixed.",
                "`open_graph` and `twitter` are single values: setting one on a page replaces the layout’s whole Open Graph or Twitter card.",
                "With no title anywhere, the page title is the app name from `otttter.toml`.",
            ]),
        ]),
        section("requests", "Layouts that read the request", vec![
            para("A layout may use `query!`, `cookie!` and the other request macros, for example to show who is signed in. Then every page inside it is rendered on every request, not just once at build time. Keep request reading in the deepest layout that needs it, so the other pages stay prebuilt."),
        ]),
        section("navigation", "Layouts stay in the browser", vec![
            para("When a visitor follows a link between two pages that share layouts, the server sends only what is inside the deepest shared layout, and the browser replaces only that part. The header in `src/layout.rs` is not sent again. See [Navigation](/docs/navigation) for the details."),
        ]),
    ])
}
