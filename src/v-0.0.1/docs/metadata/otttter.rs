const BASIC: &str = r#"pub fn metadata() -> Metadata {
    Metadata::new()
        .title("Pricing · my_app")
        .description("Plans and prices for my_app.")
        .canonical("/pricing")
}"#;

const FULL: &str = r##"pub fn metadata() -> Metadata {
    Metadata::new()
        .title("my_app")
        .description("A site built with otttter.")
        .language("en")
        .base_url("https://example.com")
        .keywords(["rust", "web"])
        .author(Author::new("Ada").url("https://example.com/ada"))
        .theme_color_for("(prefers-color-scheme: dark)", "#0c0a09")
        .color_scheme("light dark")
        .icon(Icon::new("/icon.png").sizes("192x192").kind("image/png"))
        .apple_icon("/apple-touch-icon.png")
        .robots(Robots::new().index(true).follow(true).max_image_preview("large"))
        .open_graph(
            OpenGraph::new()
                .site_name("my_app")
                .kind("website")
                .image(Image::new("/og.png").size(1200, 630).alt("The my_app logo")),
        )
        .twitter(Twitter::new().card("summary_large_image").site("@my_app"))
}"##;

const MERGE: &str = r#"src/layout.rs               title "my_app"   description "A site built with otttter."   icon "/logo.png"
src/docs/layout.rs          description "The my_app documentation."
src/docs/guide/otttter.rs   title "Guide · my_app"

The page at /docs/guide:    title "Guide · my_app"   description "The my_app documentation."   icon "/logo.png""#;

pub fn metadata() -> Metadata {
    Metadata::new().title("Metadata · OTTTTER docs").description("The OTTTTER Metadata builder: title, description, language, icons, theme colors, robots, Open Graph, Twitter cards, verification and custom tags.")
}

pub fn page() -> Node {
    doc("metadata", "Metadata", "A page or layout describes its `<head>` with `pub fn metadata() -> Metadata`. Every field is optional.", vec![
        section("basics", "The basics", vec![
            para("Start from `Metadata::new()` and chain the fields you need. Each builder method takes the value and returns the metadata, so the chain reads top to bottom."),
            code_block(Lang::Rust, "src/pricing/otttter.rs", BASIC),
            para("Layouts and pages are merged from the outermost layout in: a field set further in replaces the one further out, and fields nobody sets are left out of the page. A list field, such as icons or keywords, is replaced as a whole."),
            code_block(Lang::Text, "merging", MERGE),
            para("Without a title anywhere, the page title is the app name from `otttter.toml`. The `<html lang>` attribute comes from `language`, and is `en` when it is not set."),
        ]),
        section("fields", "Every field", vec![
            table(&["Method", "Writes"], &[
                &["`title(text)`", "`<title>`"],
                &["`description(text)`", "`<meta name=\"description\">`"],
                &["`language(code)`", "the page’s `<html lang>`"],
                &["`base_url(url)`", "nothing itself: makes the URLs of `canonical`, alternates, Open Graph media and Twitter images absolute"],
                &["`canonical(url)`", "`<link rel=\"canonical\">`"],
                &["`keywords([..])`", "`<meta name=\"keywords\">`, joined with commas"],
                &["`author(name)`, `author(Author::new(name).url(url))`", "`<meta name=\"author\">`, and `<link rel=\"author\">` with a URL; can be called more than once"],
                &["`application_name`, `generator`, `creator`, `publisher`, `category`, `classification`, `referrer`, `color_scheme`", "the `<meta name>` tag of the same name (`color-scheme`, `application-name`)"],
                &["`theme_color(color)`, `theme_color_for(media, color)`", "`<meta name=\"theme-color\">`, optionally for a media query"],
                &["`icon(..)`, `shortcut_icon(..)`, `apple_icon(..)`", "`<link rel=\"icon\">`, `\"shortcut icon\"`, `\"apple-touch-icon\"`; pass a URL or `Icon::new(url).sizes(..).kind(..).media(..)`"],
                &["`manifest(url)`", "`<link rel=\"manifest\">`"],
                &["`alternate_language(hreflang, url)`, `alternate_media(media, url)`, `alternate_type(mime, url)`", "`<link rel=\"alternate\">` with `hreflang`, `media` or `type`"],
                &["`robots(Robots)`, `googlebot(Robots)`", "`<meta name=\"robots\">` or `\"googlebot\"`"],
                &["`open_graph(OpenGraph)`", "the `og:` and `article:` properties"],
                &["`twitter(Twitter)`", "the `twitter:` tags"],
                &["`verification(Verification)`", "site verification tags for Google, Bing, Yandex, Yahoo, Pinterest, Facebook and `me`, plus `other(name, code)`"],
                &["`apple_web_app(AppleWebApp)`", "`apple-mobile-web-app-*` and `mobile-web-app-capable`"],
                &["`format_detection(FormatDetection)`", "`<meta name=\"format-detection\">` for telephone, email, address, date and url"],
                &["`itunes_app(text)`, `facebook_app_id(id)`", "`apple-itunes-app` and `fb:app_id`"],
                &["`meta(name, content)`, `meta_property(property, content)`, `link(rel, href)`", "any other tag you need"],
                &["`json_ld(json)`", "a `<script type=\"application/ld+json\">` block of structured data"],
            ]),
        ]),
        section("example", "A fuller example", vec![
            code_block(Lang::Rust, "src/layout.rs", FULL),
        ]),
        section("robots", "Robots", vec![
            para("`Robots::new()` takes `index(bool)` and `follow(bool)`, which write `index`/`noindex` and `follow`/`nofollow`, the flags `noarchive`, `nosnippet`, `noimageindex`, `nocache` and `notranslate`, and the limits `max_snippet(characters)`, `max_image_preview(size)`, `max_video_preview(seconds)` and `unavailable_after(date)`."),
        ]),
        section("open-graph", "Open Graph and Twitter cards", vec![
            para("`OpenGraph::new()` takes `title`, `description`, `url`, `site_name`, `locale`, `alternate_locale`, `kind` (the `og:type`, `website` when not set), `determiner`, `image`, `video`, `audio`, and for articles `published_time`, `modified_time`, `expiration_time`, `section`, `author` and `tag`. When it has no title or description of its own, it uses the page’s."),
            para("`Image::new(url)` takes `size(width, height)`, `alt(text)` and `kind(mime)`. A plain `&str` URL works wherever an image is expected."),
            para("`Twitter::new()` takes `card`, `site`, `site_id`, `creator`, `creator_id`, `title`, `description` and `image`. Without `card`, it is `summary`, or `summary_large_image` when the card has an image."),
            note("Social networks need absolute image URLs. Set `base_url` once in your root layout, and relative paths like `/og.png` are written as full URLs."),
        ]),
        section("navigation", "Metadata and navigation", vec![
            para("When a visitor follows an in-site link, the browser receives the new page’s metadata along with its content and updates the `<head>`. Tags both pages share, like the icon, stay in place, so the browser does not fetch them again."),
        ]),
    ])
}
