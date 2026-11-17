const TREE: &str = r#"src/
├── otttter.rs                    /
├── layout.rs                     wraps every page
├── middleware.rs                 runs before every request
├── shared.rs                     helpers for every file, no URL
├── about/
│   └── otttter.rs                /about
├── docs/
│   ├── layout.rs                 wraps /docs and below
│   ├── otttter.rs                /docs
│   └── getting-started/
│       └── otttter.rs            /docs/getting-started
├── (auth)/
│   ├── layout.rs                 wraps /login and /register only
│   ├── login/
│   │   └── otttter.rs            /login
│   └── register/
│       └── otttter.rs            /register
└── api/
    ├── health/
    │   └── action.rs             /api/health
    ├── users/
    │   └── [id]/
    │       └── action.rs         /api/users/42
    └── files/
        └── [...path]/
            └── action.rs         /api/files/a/b/c.txt"#;

const DYNAMIC: &str = r#"pub fn get() -> Json {
    json!({ "id": param!("id") })
}"#;

const CATCH_ALL: &str = r#"pub fn get() -> Json {
    json!({ "path": param!("path") })
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Routing · OTTTTER docs").description("How OTTTTER turns folders into URLs: pages, API routes, route groups, dynamic folders, conflicts and reserved names.")
}

pub fn page() -> Node {
    doc("routing", "Routing", "There is no route table to write. The path of a folder under `src/` is the URL of the page or API route inside it.", vec![
        section("folders", "Folders are URLs", vec![
            para("OTTTTER looks for these file names under `src/`:"),
            table(&["File", "Role"], &[
                &["`otttter.rs`", "a page, at its folder’s URL"],
                &["`action.rs`", "an API route, at its folder’s URL"],
                &["`layout.rs`", "wraps every page in its folder and below"],
                &["`middleware.rs`", "runs before every request in its folder and below"],
                &["`src/shared.rs`", "only directly in `src/`: helpers whose `pub` items are available in every other file; it has no URL (see [Pages](/docs/pages#shared))"],
            ]),
            para("Every other file is ignored. The folder holding a page or API route gives its URL."),
            code_block(Lang::Text, "src/", TREE),
        ]),
        section("groups", "Route groups", vec![
            para("A folder whose name is in brackets, like `(auth)` or `(marketing)`, is a route group. It is left out of the URL, so `src/(auth)/login/otttter.rs` is `/login`. Groups sort files, and give a set of pages their own layout and middleware: `src/(auth)/layout.rs` wraps the pages inside `(auth)` and no others."),
            para("A group name uses letters, digits, `-`, `_` and `.`, and cannot be empty."),
        ]),
        section("dynamic", "Dynamic folders", vec![
            para("API routes (`action.rs`) and middleware (`middleware.rs`) can sit in dynamic folders, which match any value in that part of the URL:"),
            table(&["Folder", "Matches", "Read it with"], &[
                &["`[id]`", "exactly one segment: `/api/users/42`", "`param!(\"id\")` gives `\"42\"`"],
                &["`[...path]`", "one or more segments: `/api/files/a/b/c.txt`", "`param!(\"path\")` gives `\"a/b/c.txt\"`"],
            ]),
            code_block(Lang::Rust, "src/api/users/[id]/action.rs", DYNAMIC),
            code_block(Lang::Rust, "src/api/files/[...path]/action.rs", CATCH_ALL),
            bullets(&[
                "The name inside the brackets uses letters, digits and `_`, and does not start with a digit.",
                "A `[...name]` folder takes the rest of the URL, so it must be the last folder.",
                "The same name cannot be used twice in one route.",
                "Values are matched after percent-decoding, segment by segment, so `%2F` can never act as a `/`.",
                "When several routes match, the most specific wins, segment by segment: a plain folder beats `[name]`, which beats `[...name]`.",
            ]),
            note("Pages and layouts cannot sit in dynamic folders yet, because a page is rendered ahead of time and a dynamic folder has no single page to render. A page that needs request data reads it with `query!` and the other request macros instead."),
        ]),
        section("pages-and-routes", "Pages and API routes together", vec![
            para("When a page and an API route both match a URL, the page answers. So `src/users/new/otttter.rs` serves `/users/new`, even with `src/users/[id]/action.rs` next to it. A request for a URL that is neither a page nor an API route can still be a file from `public/`; otherwise it gets the `404` page."),
        ]),
        section("conflicts", "Conflicts the build refuses", vec![
            para("OTTTTER checks the whole `src/` folder before it compiles anything, and lists every problem it finds:"),
            table(&["Problem", "Example"], &[
                &["Two pages with the same URL, through route groups", "`src/(a)/about/otttter.rs` and `src/(b)/about/otttter.rs`"],
                &["A page and an API route in the same folder", "`src/api/otttter.rs` and `src/api/action.rs`"],
                &["Two API routes matching exactly the same URLs", "`src/u/[id]/action.rs` and `src/u/[name]/action.rs`"],
                &["A page or layout in a dynamic folder", "`src/blog/[slug]/otttter.rs`"],
                &["An `otttter.rs` without `pub fn page`", "a page file that forgot its export"],
                &["An `action.rs` that exports no method", "a route file with only helper functions"],
                &["An interactive page in a folder with its own `middleware.rs`", "`src/admin/middleware.rs` next to a page with `state`"],
                &["Request macros or state in `src/shared.rs`", "`query!` or `state` in the shared file"],
                &["No pages or API routes at all", "an empty `src/`"],
            ]),
        ]),
        section("names", "Folder names", vec![
            para("A folder name becomes part of a URL, so it may only use letters, digits, `-`, `_` and `.`. It cannot start with `.`. Two names are reserved for OTTTTER’s own files: `_o` (CSS and the navigation module in the release binary) and `__otttter` (the development server). The `public/_o` folder is refused by `otttter release` for the same reason."),
        ]),
        section("public", "Files in public/", vec![
            para("Everything in `public/` is served at the same path, for `GET` and `HEAD`: `public/images/cat.png` is `/images/cat.png`. Hidden files whose names start with `.` are left out of the release binary. Middleware guards these files too: see [Middleware](/docs/middleware#guards)."),
        ]),
    ])
}
