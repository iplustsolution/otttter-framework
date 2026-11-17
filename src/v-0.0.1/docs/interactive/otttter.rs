const COUNTER: &str = r#"pub fn page() -> Node {
    let count = state(0);
    let name = state(String::new());
    let doubled = memo(count.get(), || count.get() * 2);
    let even = count.get() % 2 == 0;
    section![class: "space-y-4 p-6",
        h1![class: "text-2xl font-bold", "Count: ", count],
        p![class: "text-stone-500", "Doubled: ", doubled],
        button![
            class: if even { "rounded bg-orange-500 px-4 py-2 text-white" } else { "rounded bg-stone-800 px-4 py-2 text-white" },
            onclick: move || count.update(|n| *n += 1),
            "Add one",
        ],
        input![placeholder: "Your name", value: name, oninput: move |e: Event| name.set(e.value)],
        p!["Hello ", if name.with(String::is_empty) { "stranger".to_string() } else { name.get() }],
    ]
}"#;

const EVENTS: &str = r#"button![onclick: move || open.set(true), "Open"]
input![onkeydown: move |e: Event| if e.key == "Escape" { open.set(false) }]
input![type: "checkbox", checked: done.get(), onchange: move |e: Event| done.set(e.checked)]
form![onsubmit: move || sent.set(true), button![type: "submit", "Send"]]"#;

const EFFECTS: &str = r#"let count = state(0);
let best = state(0);
let label = memo(count.get(), || format!("{} clicks", count.get()));
effect(count.get(), move || {
    if count.get() > best.get() {
        best.set(count.get());
    }
});"#;

const WRONG: &str = r#"pub fn page() -> Node {
    let open = state(false);
    if open.get() {
        let name = state(String::new());
        return p![name];
    }
    button![onclick: move || open.set(true), "Open"]
}"#;

const RIGHT: &str = r#"pub fn page() -> Node {
    let open = state(false);
    let name = state(String::new());
    if open.get() {
        return p![name];
    }
    button![onclick: move || open.set(true), "Open"]
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Interactive pages · OTTTTER docs").description("State, effects and event handlers written in Rust: OTTTTER compiles the page to WebAssembly and updates only what changed in the browser.")
}

pub fn page() -> Node {
    doc("interactive", "Interactive pages", "A page can keep state and react to clicks and typing, written in Rust. OTTTTER compiles that page to WebAssembly and runs the same page function in the browser. There is nothing to configure and no JavaScript to write.", vec![
        section("detected", "Detected automatically", vec![
            a![href: to("/docs/interactive/demo"), class: format!("group mt-6 flex items-center justify-between gap-4 rounded-3xl border border-orange-400/30 bg-gradient-to-r from-orange-500/20 via-amber-400/10 to-transparent px-6 py-5 transition hover:border-orange-300/60 {FOCUS}"),
                span![
                    span![class: "block text-lg font-semibold text-stone-950 dark:text-white", "Try the live demo"],
                    span![class: "mt-1 block text-sm text-stone-700 dark:text-stone-300", "A counter, a class that follows state, and a greeting bound to a text field, running on this site."],
                ],
                span![aria-hidden: true, class: "text-2xl text-orange-700 transition group-hover:translate-x-1 dark:text-orange-300", "→"],
            ],
            para("A page becomes interactive when its `otttter.rs` calls `state`, `state_with`, `effect`, `effect_with_cleanup` or `memo`, or uses an event handler attribute such as `onclick`. You do not mark it. The server still renders the page’s first HTML at build time, so it arrives complete and readable; the same `page` function is also compiled to WebAssembly and takes over in the browser."),
            code_block(Lang::Rust, "src/counter/otttter.rs", COUNTER),
        ]),
        section("state", "State", vec![
            para("`let count = state(0);` gives a `State<T>`, a small handle you can copy into closures. `state_with(|| ..)` computes the first value only once."),
            table(&["Method", "Does"], &[
                &["`count.get()`", "a clone of the value"],
                &["`count.with(|v| ..)`", "reads the value without cloning it"],
                &["`count.set(v)`", "replaces the value"],
                &["`count.update(|v| ..)`", "changes the value in place"],
            ]),
            para("A `State` can be shown directly, `p![\"Count: \", count]`, or used as an attribute value, `input![value: name]`. Setting it renders the page again."),
        ]),
        section("events", "Events", vec![
            para("These attributes take a Rust closure: `onclick`, `ondblclick`, `oninput`, `onchange`, `onsubmit`, `onkeydown`, `onkeyup`, `onfocus`, `onblur`, `onmouseenter` and `onmouseleave`. Write `move || ..` when you do not need the event, or `move |e: Event| ..` when you do; the `: Event` annotation is required. A string, as in HTML, does not compile."),
            code_block(Lang::Rust, "", EVENTS),
            para("`Event` has four fields: `kind`, `value` (the text of an input), `checked` (a checkbox) and `key` (the key pressed). `onsubmit` always prevents the browser’s own form submission, so the page stays where it is."),
        ]),
        section("effects", "Effects and memo", vec![
            bullets(&[
                "`effect(deps, || ..)` runs after the first render, and again whenever `deps` changes. `deps` is any value that implements `PartialEq`.",
                "`effect_with_cleanup(deps, || { ..; move || cleanup })` also returns a closure that runs before the effect runs again.",
                "`memo(deps, || compute)` returns the computed value and recomputes it only when `deps` changes.",
            ]),
            code_block(Lang::Rust, "", EFFECTS),
        ]),
        section("updates", "How updates work", vec![
            para("When state changes, the page function runs again. The new tree is compared with the previous one, and only the differences are applied to the page: a text, an attribute, an inserted or a removed element. An input you are typing in keeps its focus."),
        ]),
        section("rules", "Rules", vec![
            table(&["Rule", "Why"], &[
                &["Call hooks at the top of `page()`, in the same order on every render. Never inside `if`, `match`, loops or after an early `return`.", "Hooks are matched by their order. Breaking it panics with a message naming the hook."],
                &["Keep state in pages, not in layouts or `src/shared.rs`.", "A layout or shared file that uses them stops the build with a message saying so."],
                &["An interactive page cannot read the request with `query!`, `cookie!` and the others, and neither can a layout around it.", "It runs in the browser, which has no request to read. The build stops and says so; read the request in an `action.rs` instead."],
                &["For a checkbox, write `checked: flag.get()`.", "The value must be a `bool`."],
                &["Lists are matched by position.", "There are no keys yet, so inserting at the front re-renders the rows after it."],
                &["Write `tbody![]` inside `table![]`, and never put block elements such as `div!` inside `p![]`.", "Browsers rewrite that HTML, so the page and its state would disagree. The page then reloads itself."],
                &["Do not name helper functions `state`, `effect` or `memo`.", "OTTTTER detects interactive pages by those names."],
                &["Use whole class names in the source: `if on { \"bg-orange-500\" } else { \"bg-stone-800\" }`.", "The release build finds an interactive page’s classes in its source text and first render, and drops any other class name, so text from a visitor can never select a style."],
                &["Keep an interactive page out of any folder or route group that has its own `middleware.rs`. A site-wide `src/middleware.rs` is fine.", "The page’s code is part of the browser module that visitors download, so a guard on its folder could not protect it. The build stops and explains this. The browser module itself is served through the site-wide middleware."],
            ]),
            para("This breaks the order rule, because the second hook only exists on some renders:"),
            code_block(Lang::Rust, "wrong", WRONG),
            para("Call both hooks first, then decide what to show:"),
            code_block(Lang::Rust, "right", RIGHT),
        ]),
        section("requirements", "Requirements and size", vec![
            para("Interactive pages are compiled to WebAssembly, which needs the Rust target once:"),
            code_block(Lang::Shell, "", "rustup target add wasm32-unknown-unknown"),
            para("If it is missing, `otttter dev` and `otttter release` stop and print this exact command. An app with interactive pages ships one browser module for the whole app, and every page names it, so the browser fetches it once and then keeps it: it is served under a name derived from its contents and cached for a year. The module also holds the app’s `src/shared.rs`. An app without interactive pages ships no module."),
        ]),
        section("limits", "Limits today", vec![
            bullets(&[
                "No timers and no network requests from browser code yet.",
                "No state shared between pages.",
                "State starts over when you navigate away and come back.",
            ]),
        ]),
    ])
}
