const MARKERS: &str = r#"<body>
<!--o:-->
  <header>…</header>                   from src/layout.rs
  <main>
    <!--o:/-->
      <nav>…docs sidebar…</nav>        from src/docs/layout.rs
      <!--o:/docs-->
        <article>…the page…</article>   from src/docs/pages/otttter.rs
      <!--/o:/docs-->
    <!--/o:/-->
  </main>
<!--/o:-->
</body>"#;

const RELOAD: &str = r#"a![href: "/downloads", data-reload: true, "Downloads"]"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Navigation · OTTTTER docs").description("How OTTTTER's in-site navigation sends and swaps only the part of a page that changed, when it falls back to a normal page load, and how to opt a link out.")
}

pub fn page() -> Node {
    doc("navigation", "Navigation", "When a visitor follows a link inside your site, OTTTTER sends only the part of the page that changed and swaps it in place. You write ordinary links; there is nothing to set up.", vec![
        section("regions", "Pages are made of regions", vec![
            para("Every page is rendered inside its layouts, and each layout’s `children` sits between two invisible HTML comments. The whole body is one more region. For a page in `src/docs/pages/` with layouts in `src/` and `src/docs/`, the body has this shape:"),
            code_block(Lang::Text, "HTML", MARKERS),
        ]),
        section("click", "What happens on a click", vec![
            numbered(&[
                "The browser’s navigation module sees a click on an ordinary link to a page of the same site.",
                "It asks the server for that URL and says which regions the current page shows.",
                "The server finds the deepest layout both pages share and answers with only what is inside it, plus the new page’s `<head>` metadata and stylesheets. Going from `/docs/pages` to `/docs/layouts` sends just the article: the header and the sidebar stay in the browser.",
                "The browser loads any new stylesheet first, so the page never shows unstyled, then replaces that one region, updates the `<head>`, the `<html lang>` and the address bar, and scrolls to the top, or to the `#anchor` in the link.",
            ]),
            para("Each navigation request also carries a signed token from the visitor’s session cookies, and the server answers it only when the token matches the session (see [Sessions and request tokens](/docs/sessions)). The request goes to the same URL as a full page load, so every middleware runs exactly as it would for one. Back and forward buttons work the same way. In the `<head>`, tags both pages share, such as the icon, stay in place and are not fetched again."),
        ]),
        section("normal-loads", "When it is a normal page load", vec![
            para("The browser does an ordinary page load, exactly as without OTTTTER, when the link:"),
            bullets(&[
                "opens in another tab or window: a middle click, a click with Ctrl, Shift, Alt or Cmd held, or a `target` other than `_self`,",
                "has a `download` attribute,",
                "goes to another website, or is not an `http` or `https` link,",
                "only jumps to an `#anchor` on the page already shown,",
                "has `data-reload`.",
            ]),
            code_block(Lang::Rust, "", RELOAD),
            para("Use `data-reload` for a link that should always load the whole document."),
        ]),
        section("fallbacks", "Fallbacks", vec![
            para("Whenever anything is not as expected, the navigation turns into a normal page load of the same URL:"),
            bullets(&[
                "The answer is not a success, comes from another origin after a redirect, or is not a navigation answer at all.",
                "The URL is an API route, a file from `public/` or nothing at all. The server answers the navigation request with an empty `204` and runs nothing; the browser then makes the one real request. So a link to an API route never runs its handler twice.",
                "The new HTML contains a `<script>`, which would not run if it were swapped in.",
                "The request fails, or the module stops on a broken rule. After that, every link on the page is a normal link until the next full load.",
            ]),
            para("Without WebAssembly or JavaScript, links are simply links: every page is a complete HTML document and works on its own."),
        ]),
        section("how", "How it is built", vec![
            para("The decisions (which clicks to take over, what to ask for, whether an answer is safe to use and exactly what to change) are made by Rust compiled to WebAssembly, without Rust’s standard library to keep the file small. A small loader script starts the module and carries out the steps it returns, because browsers only let WebAssembly reach the page through JavaScript."),
            para("Both files are added to every page by OTTTTER, served from `/_o/` with names that change with their contents, and cached by browsers for a year. They are allowed by the default Content-Security-Policy, which permits scripts from the site itself and WebAssembly, and nothing inline."),
            note("Answers to navigation requests are sent with `Vary` on the navigation headers, so a cache never hands the partial answer to a normal page load, or the reverse."),
        ]),
    ])
}
