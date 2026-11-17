pub fn metadata() -> Metadata {
    Metadata::new().title("Privacy policy · OTTTTER").description("What the OTTTTER website collects: no accounts, no analytics, no advertising, no third-party requests, two strictly necessary security cookies, and the support tickets you choose to send.")
}

pub fn page() -> Node {
    div![id: "page-privacy", class: format!("{PAD} pt-14 pb-8"),
        doc("privacy", "Privacy policy", "This policy covers this website. In short: there are no accounts, no analytics, no advertising and no tracking. The only personal information the site stores is what you type into the support form, if you send one.", vec![
            section("updated", "Last updated", vec![
                p![class: "mt-5 text-stone-700 dark:text-stone-300", time![datetime: "2026-11-16", class: "font-semibold text-stone-950 dark:text-white", "16 November 2026"]],
            ]),
            section("site", "What this site is", vec![
                para("This is the website of the OTTTTER web framework, built with OTTTTER itself. Its pages are prepared ahead of time and are the same for every visitor. There is no sign-up, no comments and no search box. The interactive demo in the docs has a text field, but what you type there stays in your browser and is never sent."),
            ]),
            section("support-form", "The support form", vec![
                para("The [support form](/support) is the one place where you send information. When you submit it, the server stores, in a file on the server: your name, your email address, the topic you chose, the OTTTTER version you entered, the details you wrote, and the time it was received. This is used only to answer your ticket. The form collects nothing else."),
                para("The form has a hidden field that people never fill in. When it is filled, the submission is treated as automated and nothing is stored."),
            ]),
            section("collect", "What is not collected", vec![
                bullets(&[
                    "No accounts: there is nothing to sign up for or log into.",
                    "No analytics: no page-view counters, heat maps or fingerprinting.",
                    "No advertising, and no advertising or social media trackers.",
                    "No visitor database: apart from the request logs and the support tickets described here, the server keeps no record of visitors.",
                ]),
            ]),
            section("cookies", "Two security cookies", vec![
                para("When a page loads, the server sets two first-party cookies that are strictly necessary for the site’s security. Together they let the server verify that in-site navigation requests, which load the next page faster by fetching only the part that changed, come from a browser that loaded this site."),
                bullets(&[
                    "Their names depend on how you connect. Over HTTPS they are `__Host-otttter-session` and `__Host-otttter-token`, marked `Secure` so they are only sent over encrypted connections; over plain HTTP, as when the site runs on a developer’s own computer, they are `otttter-session` and `otttter-token`.",
                    "The session cookie holds a random session identifier and a signature. Your browser keeps it from the page’s own scripts (`HttpOnly`).",
                    "The token cookie holds a token derived from the same identifier and a signature. The site’s navigation script sends it with each in-site navigation request, and the server checks that it matches the session cookie.",
                    "They hold no personal data, and are not used for tracking or to recognise you on other websites.",
                    "They are never shared with anyone. The server checks their signatures and keeps no copy or record of them.",
                    "They expire after 24 hours.",
                ]),
                para("Because they are strictly necessary for the site to work securely and hold no personal data, the site does not ask for consent to set them. If you block cookies, the site still works: links simply load whole pages."),
            ]),
            section("third-parties", "No third-party requests", vec![
                para("The released site loads nothing from other servers. Its pages, styles, scripts, WebAssembly modules and images are all served by this site itself, and it uses the fonts already installed on your device."),
            ]),
            section("logs", "Server logs", vec![
                para("The server may write one log line per request, to keep the site running and to find errors. A line records the time (UTC), a random request ID, the request method and path, the status code, the size of the answer, how long it took, and a shortened network address: the last part of an IPv4 address is set to 0, and an IPv6 address is cut to its first 48 bits. It never records the query string, headers, cookies or request bodies. A reverse proxy in front of the server may keep similar logs of its own."),
            ]),
            section("rights", "Your choices", vec![
                para("The site keeps no account or profile about you. To ask about a ticket you sent, including having it deleted, use the support form with the same email address. You can clear or block the security cookies in your browser at any time."),
            ]),
            section("changes", "Changes", vec![
                para("Changes to this policy are published on this page, with a new date at the top."),
            ]),
            section("contact", "Contact", vec![
                para("Questions about this policy are welcome through the [support form](/support)."),
            ]),
        ]),
    ]
}
