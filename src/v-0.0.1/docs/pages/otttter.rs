const MINIMAL: &str = r#"pub fn page() -> Node {
    h1!["Hello"]
}"#;

const ATTRIBUTES: &str = r#"pub fn page() -> Node {
    form![action: "/api/subscribe", method: "post", class: "flex flex-col gap-2",
        label![for: "email", "Email"],
        input![type: "email", id: "email", name: "email", required: true, aria-describedby: "email-help"],
        p![id: "email-help", class: "text-sm text-stone-500", "One message a month."],
        button![type: "submit", disabled: false, class: "rounded bg-stone-900 px-4 py-2 text-white", "Subscribe"],
    ]
}"#;

const ATTRIBUTES_HTML: &str = r#"<form action="/api/subscribe" method="post" class="flex flex-col gap-2">
<label for="email">Email</label>
<input type="email" id="email" name="email" required aria-describedby="email-help">
<p id="email-help" class="text-sm text-stone-500">One message a month.</p>
<button type="submit" class="rounded bg-stone-900 px-4 py-2 text-white">Subscribe</button>
</form>"#;

const COMPOSE: &str = r#"const POSTS: &[(&str, &str)] = &[
    ("/blog/hello", "Hello, world"),
    ("/blog/tailwind", "Styling with Tailwind"),
];

pub fn page() -> Node {
    section![class: "mx-auto max-w-2xl p-8",
        h1![class: "text-3xl font-bold", "Blog"],
        ul![class: "mt-6 space-y-2",
            POSTS.iter().map(|(href, title)| li![post_link(href, title)]).collect::<Vec<Node>>(),
        ],
        empty_note(POSTS.is_empty()),
    ]
}

fn post_link(href: &str, title: &str) -> Node {
    a![href: href, class: "text-orange-700 underline", title]
}

fn empty_note(empty: bool) -> Option<Node> {
    empty.then(|| p![class: "text-stone-500", "No posts yet."])
}"#;

const SHARED: &str = r#"pub const CARD: &str = "rounded-2xl border border-stone-200 p-6";

pub fn card(title: &str, text: &str) -> Node {
    div![class: CARD,
        h2![class: "font-semibold", title],
        p![class: "mt-2 text-sm text-stone-600", text],
    ]
}"#;

const SHARED_USE: &str = r#"pub fn page() -> Node {
    section![class: "grid gap-4 p-8 sm:grid-cols-2",
        card("Fast", "Pages are built ahead of time."),
        card("Safe", "Text is always escaped."),
    ]
}"#;

const ESCAPING: &str = r#"p!["<b>bold</b> & \"quoted\""]
a![href: "javascript:alert(1)", "Click"]"#;

const ESCAPING_HTML: &str = r#"<p>&lt;b&gt;bold&lt;/b&gt; &amp; &quot;quoted&quot;</p>
<a href="about:blank#blocked">Click</a>"#;

const CLASSES: &str = r#"fn badge(active: bool) -> Node {
    let class = if active {
        "rounded bg-green-100 px-2 text-green-800"
    } else {
        "rounded bg-stone-100 px-2 text-stone-600"
    };
    span![class: class, if active { "Active" } else { "Paused" }]
}"#;

const PER_REQUEST: &str = r#"pub fn page() -> Node {
    let name = query!("name", "there");
    h1![class: "text-3xl font-bold", format!("Hello, {name}")]
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Pages · OTTTTER docs").description("Write pages with OTTTTER's tag macros: attributes, children, escaping, Tailwind classes, shared helpers, and pages rendered per request.")
}

pub fn page() -> Node {
    doc("pages", "Pages", "A page is a file named `otttter.rs`. Its folder is its URL, and its `page` function returns the HTML.", vec![
        section("page-file", "The page file", vec![
            para("Every `otttter.rs` must export `pub fn page() -> Node`. It may also export `pub fn metadata() -> Metadata` for its title, description and the rest of its `<head>` (see [Metadata](/docs/metadata)). Both must be `pub`: a private `fn page` stops the build with a message saying so."),
            code_block(Lang::Rust, "src/hello/otttter.rs", MINIMAL),
            para("The file is compiled as its own module, with the prelude already imported: `Node`, `Metadata` and its parts, `Json`, `Request`, `Response`, the request macros, every tag macro, and every `pub` item of `src/shared.rs`. Each file is separate, so two pages can both define a `fn card` without a clash."),
        ]),
        section("tags", "Tag macros", vec![
            para("There is one macro per HTML element: `div!`, `p!`, `a!`, `img!`, `table!`, `form!`, `button!`, `svg!` and so on, including `main!`, `article!`, `section!`, `nav!`, `header!` and `footer!`. Void elements such as `img!`, `br!` and `input!` are written without a closing tag. For any other element, use `tag!` with its name:"),
            code_block(Lang::Rust, "", r#"tag!["my-widget", class: "block", p!["inside"]]"#),
            note("There is no `body!` tag macro. OTTTTER writes the document’s `<html>`, `<head>` and `<body>` itself, and `body!` is the macro that reads a request body."),
        ]),
        section("attributes", "Attributes", vec![
            para("Inside a tag macro, write an attribute as `name: value` and a child as a plain value, separated by commas, in any order. Names with hyphens work as they are (`aria-label`, `data-reload`), and so do Rust keywords such as `for` and `type`. Any other name can be written as a string: `\"xlink:href\": \"#icon\"`."),
            code_block(Lang::Rust, "src/subscribe/otttter.rs", ATTRIBUTES),
            para("That renders this HTML (line breaks added for reading):"),
            code_block(Lang::Text, "HTML", ATTRIBUTES_HTML),
            table(&["Value", "Renders"], &[
                &["`\"text\"`, `String`", "`name=\"text\"`, escaped"],
                &["`3`, `2.5`, any number", "`name=\"3\"`"],
                &["`true` / `false`", "`name` / nothing (for `aria-*` and `data-*`: `\"true\"` / `\"false\"`)"],
                &["`Some(value)` / `None`", "the value / nothing"],
                &["`class: \"\"`", "nothing: an empty class attribute is left out"],
            ]),
            note("`style:` is a compile error. OTTTTER apps are styled with Tailwind classes only: write `class: \"...\"`."),
        ]),
        section("children", "Children", vec![
            para("A child can be text (`&str`, `String`, a number, a `char` or a `bool`), another tag macro, any `Node`, a `Vec` of them, or an `Option` of one, which renders nothing when it is `None`. An iterator of nodes becomes a child with `.collect::<Vec<Node>>()`."),
        ]),
        section("composition", "Helper functions", vec![
            para("Split a page into functions that return `Node`, in the same file:"),
            code_block(Lang::Rust, "src/blog/otttter.rs", COMPOSE),
        ]),
        section("shared", "Helpers for every file: src/shared.rs", vec![
            para("Helpers that several files need go in `src/shared.rs`. Every `pub fn` and `pub const` in it is available in every page, layout, API route and middleware, as if each file started with `use crate::shared::*`. The file itself gets the prelude and the tag macros, like a page."),
            code_block(Lang::Rust, "src/shared.rs", SHARED),
            code_block(Lang::Rust, "src/features/otttter.rs", SHARED_USE),
            para("Two things are not allowed in `src/shared.rs`, and the build stops with a message if it finds them:"),
            bullets(&[
                "Reading the request with `query!`, `param!`, `body!`, `headers!` or `cookie!`. OTTTTER decides whether a page is built ahead or per request by reading that page’s own file, so read the value in the page and pass it to the helper.",
                "State, effects and event handlers (`state`, `effect`, `memo`, `onclick` and the rest). Keep those in the [interactive page](/docs/interactive) itself.",
            ]),
            para("Only `otttter.rs`, `layout.rs`, `action.rs`, `middleware.rs` and `src/shared.rs` are compiled. Any other `.rs` file in `src/` is never read. This website keeps all of its helpers, including the code highlighting on this page, in its own `src/shared.rs`."),
        ]),
        section("escaping", "Text is escaped", vec![
            para("Text children and attribute values are escaped when the page is rendered: `&`, `<`, `>`, `\"` and `'` become entities, so text can never become markup. In attributes that hold a URL (`href`, `src`, `action`, `formaction` and others), a `javascript:` or `vbscript:` URL is replaced by `about:blank#blocked`. So is a `data:` URL, except in `src`, `poster` and `srcset`, where it is an image or media file."),
            code_block(Lang::Rust, "", ESCAPING),
            code_block(Lang::Text, "HTML", ESCAPING_HTML),
            para("This is also why code samples like the ones on this page are plain Rust strings in a `pre!` and `code!`: the `<` and `>` inside them are escaped for you."),
            note("A raw string `r#\"…\"#` ends at the first `\"#`. A sample that contains `\"#`, such as a color `\"#0c0a09\"`, ends the string early, and the compiler then reports confusing errors further on. Add a `#` on both sides: `r##\"…\"##`."),
        ]),
        section("styling", "Styling with Tailwind", vec![
            para("Style elements with Tailwind CSS classes in `class:`. During `otttter dev`, pages load Tailwind’s browser build, so any class works at once. `otttter release` runs Tailwind’s standalone CLI for each page, with exactly the classes found in that page, renames every class to a short name such as `a` or `bK`, and links the page to its own CSS file."),
            para("For a page built ahead of time, classes are read from its rendered HTML, so a class string chosen in code works as long as it appears in what the page renders:"),
            code_block(Lang::Rust, "", CLASSES),
            para("Use whole class names. A name glued together from pieces works only if the finished name ends up in the HTML. On [interactive pages](/docs/interactive) and pages rendered per request, a class name the build did not see in the page’s source or first render is dropped, so text from a visitor can never select a style."),
        ]),
        section("per-request", "Built ahead, or rendered per request", vec![
            para("A page is rendered once, when the app is built, and the server sends that HTML to everyone. If the page file, or one of its layouts, uses `query!`, `param!`, `body!`, `headers!` or `cookie!`, OTTTTER renders it on every request instead, after the middleware, exactly like an API route. Nothing else needs to change."),
            code_block(Lang::Rust, "src/hello/otttter.rs", PER_REQUEST),
            para("With `/hello?name=Ada` the heading reads “Hello, Ada”, escaped like any other text. The macros return a `String`, empty when the value is missing, or the default you pass as a second argument."),
            bullets(&[
                "OTTTTER decides by reading the file’s source: a macro name inside a comment or a string does not count.",
                "The page’s CSS is still made at build time, from a render with an empty request and the page’s source. Write every class the page can use as a whole string in its file.",
                "If the page panics, that request is answered with `500` and nothing it rendered is sent.",
                "Pages answer `GET` and `HEAD`. Any other method gets `405` with `Allow: GET, HEAD`.",
            ]),
        ]),
        section("interactive", "Pages that react in the browser", vec![
            para("A page that keeps state and handles clicks or typing is compiled to WebAssembly as well, and updates itself in the browser. See [Interactive pages](/docs/interactive)."),
        ]),
    ])
}
