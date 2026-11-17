const LAYOUT: &str = r#"my_app/
├── Cargo.toml
├── otttter.toml
├── README.md
├── .gitignore
├── public/
│   └── logo.png
└── src/
    └── otttter.rs"#;

const CONFIG: &str = r#"[app]
name = "my_app"

[server]
host = "127.0.0.1"
port = 3000

[tailwind]
cdn = "https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4"

[security]
cookies = []
hosts = []"#;

const ABOUT: &str = r#"pub fn metadata() -> Metadata {
    Metadata::new().title("About · my_app")
}

pub fn page() -> Node {
    article![class: "mx-auto max-w-2xl px-6 py-16",
        h1![class: "text-4xl font-bold tracking-tight", "About"],
        p![class: "mt-4 text-lg text-stone-600", "This page lives in src/about/otttter.rs."],
        a![href: "/", class: "mt-8 inline-block text-orange-700 underline", "Back to the home page"],
    ]
}"#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Getting started · OTTTTER docs").description("Download and set up OTTTTER, create an app, run the development server and write your first page.")
}

pub fn page() -> Node {
    doc("getting-started", "Getting started", "From one downloaded file to a running app with its own page.", vec![
        section("requirements", "Requirements", vec![
            bullets(&[
                "A Rust toolchain with `cargo`, from `https://rustup.rs`. OTTTTER compiles your app with it, in development and for release. Pages that run in the browser also need the WebAssembly target: `rustup target add wasm32-unknown-unknown`.",
                "A network connection the first time you build. In development, pages load Tailwind’s browser build from the CDN set in `otttter.toml`. The first `otttter release` downloads Tailwind’s standalone CLI (about 85 MB, once per version) into `~/.otttter/tailwind/` with `curl`.",
            ]),
        ]),
        section("download", "Download OTTTTER", vec![
            para("OTTTTER is one program in one file. There is nothing to clone and nothing to compile first. Verified developers get the file for their computer; access is requested through the [support form](/support#access). The [Download](/download) page has the short version of this section."),
            table(&["Your computer", "File"], &[
                &["macOS, Apple Silicon or Intel", "`otttter-macos`"],
                &["Linux, x86_64, any distribution", "`otttter-linux-x86_64`"],
                &["Windows, 64-bit", "`otttter-windows-x86_64.exe`"],
            ]),
            para("Each release also has a `SHA256SUMS` file. Before running a download, compare its checksum with the line for your file:"),
            code_block(Lang::Shell, "macOS and Linux", "shasum -a 256 otttter-macos"),
            code_block(Lang::Shell, "Windows PowerShell", "Get-FileHash -Algorithm SHA256 .\\otttter-windows-x86_64.exe"),
        ]),
        section("install", "Set it up", vec![
            para("Run the downloaded file once with `setup`. It copies itself to `.otttter/bin` in your home folder under the name `otttter` and puts that folder on your `PATH`, so the command works from any folder."),
            code_block(Lang::Shell, "macOS", "chmod +x otttter-macos\nxattr -d com.apple.quarantine otttter-macos\n./otttter-macos setup"),
            code_block(Lang::Shell, "Linux", "chmod +x otttter-linux-x86_64\n./otttter-linux-x86_64 setup"),
            code_block(Lang::Shell, "Windows PowerShell", ".\\otttter-windows-x86_64.exe setup"),
            para("Open a new terminal afterwards and check it with `otttter --version`. The downloaded file is no longer needed."),
            table(&["Detail", "What happens"], &[
                &["Where it goes", "`~/.otttter/bin/otttter`, or `.otttter\\bin\\otttter.exe` in your user folder on Windows."],
                &["How `PATH` is set", "One line is added to your shell's profile: `~/.zshrc` for zsh, `~/.bash_profile` or `~/.bashrc` for bash, `~/.config/fish/config.fish` for fish, otherwise `~/.profile`. On Windows the folder is added to your user `PATH`. Running `setup` again adds nothing twice."],
                &["`setup --no-path`", "Copy the program but leave `PATH` alone, and print the folder to add yourself."],
                &["Updating", "Download the newer file and run its `setup`. It replaces the old program."],
            ]),
            note("The files are not signed with an Apple or Microsoft certificate yet. On macOS, a file downloaded with a browser is quarantined and will not start until the `xattr` line above removes that mark. On Windows, SmartScreen may show a warning the first time: choose More info, then Run anyway. Check the SHA-256 first so you know the file is the one that was published."),
            para("The framework itself is inside the program. The first time you build an app, OTTTTER unpacks it to `~/.otttter/framework/` and checks that copy against the program on every run, restoring it if anything was changed."),
            para("You now have one program, `otttter`, with five commands: `setup`, `new`, `dev`, `release` and `start`."),
        ]),
        section("create", "Create an app", vec![
            code_block(Lang::Shell, "", "otttter new my_app"),
            para("This creates the folder `my_app` with a home page and runs `git init` in it. Two options change that:"),
            table(&["Option", "Effect"], &[
                &["`--path <DIR>`", "Create the app inside `<DIR>` instead of the current folder."],
                &["`--no-git`", "Do not run `git init`. Without Git installed, this step is skipped anyway."],
            ]),
            para("The name becomes the folder name and the Rust package name, so it must start with a lowercase letter and use only lowercase letters, digits, `-` and `_`. It cannot end with `-` or `_`, repeat them (`--`, `__`), be a Rust keyword, or be a reserved name such as `otttter`, `test` or `build`."),
        ]),
        section("dev", "Run the development server", vec![
            code_block(Lang::Shell, "", "cd my_app\notttter dev"),
            para("`otttter dev` compiles the app, lists its routes and serves it at `http://127.0.0.1:3000`. When that port is taken it tries the next nine. Every time you save a file in `src/` or `public/`, it rebuilds and the browser reloads by itself. If the app does not compile, the error is shown in the browser and in the terminal, and the server keeps watching."),
            para("Pass `--port 4000` or `--host 0.0.0.0` to listen somewhere else."),
        ]),
        section("layout", "Project layout", vec![
            code_block(Lang::Text, "my_app/", LAYOUT),
            table(&["Path", "What it is"], &[
                &["`src/otttter.rs`", "The home page, served at `/`."],
                &["`public/`", "Files served as they are: `public/logo.png` is `/logo.png`."],
                &["`otttter.toml`", "The app’s name, the address it listens on, the Tailwind settings and the security lists."],
                &["`Cargo.toml`", "The package’s name and version. OTTTTER does not build this package directly: it generates its own crate around your files."],
                &["`target/`", "Created by the first build: compiled code. Ignored by Git."],
                &["`build/`", "Created by `otttter release`: the release binary. Ignored by Git."],
            ]),
            note("Run the app with the `otttter` commands. `cargo run` does not work in an OTTTTER app: OTTTTER writes the crate it compiles under `target/otttter/`, around your files."),
        ]),
        section("config", "otttter.toml", vec![
            code_block(Lang::Toml, "otttter.toml", CONFIG),
            para("The file names the app, the address it listens on, the Tailwind settings, and two security lists: the cookies your code may read and the host names the site answers for. Every key is explained in [Configuration](/docs/configuration)."),
        ]),
        section("first-page", "Your first page", vec![
            para("Create the file `src/about/otttter.rs`. The folder `about` makes its URL `/about`."),
            code_block(Lang::Rust, "src/about/otttter.rs", ABOUT),
            para("Save it, and `otttter dev` rebuilds and adds `/about` to the routes it lists. Nothing is imported at the top of the file: the tag macros, `Node`, `Metadata` and the rest of the prelude are available in every route file."),
        ]),
        section("next", "Next steps", vec![
            div![class: "mt-6 grid items-center gap-6 sm:grid-cols-[1fr_12rem]",
                bullets(&[
                    "[Pages](/docs/pages): tag macros, attributes, styling and shared helpers.",
                    "[Layouts](/docs/layouts): a header and footer around every page.",
                    "[Deployment](/docs/deployment): build the binary and put it online.",
                ]),
                div![class: format!("mx-auto w-48 overflow-hidden rounded-3xl {CREAM} sm:w-full"),
                    art("/art/install.avif", "An otter lying on a ledge, smiling, one paw hanging over the edge", (1254, 1254), true, "h-auto w-full"),
                ],
            ],
        ]),
    ])
}
