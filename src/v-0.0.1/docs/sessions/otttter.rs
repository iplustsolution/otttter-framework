const COOKIES: &str = "set-cookie: otttter-device=…; Path=/; Max-Age=2592000; HttpOnly; SameSite=Lax\nset-cookie: otttter-session=…; Path=/; Max-Age=86400; HttpOnly; SameSite=Lax\nset-cookie: otttter-token=…; Path=/; Max-Age=86400; SameSite=Strict";

const SECURE_COOKIES: &str = "set-cookie: __Host-otttter-device=…; Path=/; Max-Age=2592000; HttpOnly; SameSite=Lax; Secure\nset-cookie: __Host-otttter-session=…; Path=/; Max-Age=86400; HttpOnly; SameSite=Lax; Secure\nset-cookie: __Host-otttter-token=…; Path=/; Max-Age=86400; SameSite=Strict; Secure\nstrict-transport-security: max-age=31536000";

const SECRET: &str = "export OTTTTER_SECRET=\"<the value you generated once>\"\n./build/my_app";

pub fn metadata() -> Metadata {
    Metadata::new().title("Sessions and request tokens · OTTTTER docs").description("The three signed cookies OTTTTER sets, how a session is bound to one device, browser and network, how in-site navigation requests are verified, and how to keep the secret stable across restarts and instances.")
}

pub fn page() -> Node {
    doc("sessions", "Sessions and request tokens", "Every OTTTTER app gives each browser a signed session, and accepts in-site navigation requests only from a browser that holds it. It is on by default and needs no code.", vec![
        section("cookies", "The three cookies", vec![
            para("On a full page load, when the browser has no valid set yet, the server sets three cookies. Over plain HTTP, as in local development:"),
            code_block(Lang::Text, "HTTP response headers", COOKIES),
            para("Over HTTPS the names carry the `__Host-` prefix and the cookies carry `Secure`. The prefix makes browsers refuse any attempt by another subdomain to set or overwrite them. Over HTTPS the server reads only the prefixed cookies, and every answer also gets `Strict-Transport-Security`:"),
            code_block(Lang::Text, "HTTP response headers, over HTTPS", SECURE_COOKIES),
            note("Set `[security] https = true` in `otttter.toml`, or have your proxy send `X-Forwarded-Proto: https`. Without either, OTTTTER sees plain HTTP: it uses the unprefixed names, leaves out `Secure`, and sends no `Strict-Transport-Security`."),
            table(&["Cookie", "Holds", "Readable by the page"], &[
                &["`otttter-device`, over HTTPS `__Host-otttter-device`", "a random 128-bit device id, signed, with its expiry", "no (`HttpOnly`)"],
                &["`otttter-session`, over HTTPS `__Host-otttter-session`", "a random 128-bit session id and its binding, signed, with its expiry", "no (`HttpOnly`)"],
                &["`otttter-token`, over HTTPS `__Host-otttter-token`", "a token derived from the same id, signed, with its expiry", "yes, so the navigation module can send it"],
            ]),
            bullets(&[
                "All are signed with HMAC-SHA256 under a server secret. A made-up or altered value fails the signature.",
                "The session and token last 24 hours. A full page load renews them when less than 12 hours remain.",
                "The device cookie lasts 30 days and is signed again, with the same id, when less than 15 days remain.",
                "They hold no personal data: the binding is a keyed hash, not the address or the browser name.",
                "They always reach OTTTTER, whatever `[security] cookies` lists.",
                "The response that sets them is marked `private`, so shared caches never store it.",
            ]),
        ]),
        section("binding", "What a session is bound to", vec![
            para("A session cookie only counts on the request it was issued for. When it is issued, the server computes a keyed hash over three things and signs it into the cookie; on every later request it computes the hash again and compares:"),
            bullets(&[
                "the device id, from the device cookie",
                "the browser, from the `User-Agent`, `Accept-Language`, `Sec-CH-UA-Platform` and `Sec-CH-UA-Mobile` headers",
                "the network, from the first three bytes of the visitor’s IPv4 address or the first six of an IPv6 address",
            ]),
            para("If any of them differs, the session does not exist for that request: a session cookie copied to another browser, another program or another network is worth nothing there. The visitor is never locked out. The next full page load issues a new session on the same device."),
            para("What this does not do: someone who copies all three cookies and sends them from the same network with the same headers is accepted until the session expires, because nothing tells the two apart. Sessions are not stored on the server, so one cannot be revoked before its expiry. `HttpOnly`, `Secure`, the `__Host-` prefix and the Content-Security-Policy are what keep the cookies from being copied in the first place."),
            para("A visitor whose address changes, on mobile data, behind some corporate proxies or when a VPN connects, gets a new session at the next page load. If your visitors roam a lot, set `[security] roaming = true` to leave the network out of the binding."),
        ]),
        section("navigation", "How navigation requests are checked", vec![
            para("Every in-site navigation request, the one that fetches only the changed part of a page, must carry the session cookie and the token in the `x-otttter-token` header, and both must belong to the same session. The check runs before any middleware."),
            para("If it fails, the server answers with an empty `204` that means “load this normally”. It runs nothing and reveals nothing. The browser then makes one ordinary page load, which issues fresh cookies."),
            para("Another website cannot read the token cookie, so it cannot make a visitor’s browser send a valid navigation request to your app."),
        ]),
        section("secret", "The secret", vec![
            para("By default the server makes a random secret every time it starts. After a restart, the first click in each open tab becomes one normal page load, and new cookies are issued."),
            para("To run several instances behind one load balancer, or to keep sessions across restarts, give every instance the same secret in the `OTTTTER_SECRET` environment variable, at least 32 random characters. Generate it once, for example with `openssl rand -hex 32`, keep it where your process manager reads its environment, and do not commit it:"),
            code_block(Lang::Shell, "", SECRET),
            para("A shorter value, an empty one, one that repeats the same few characters, or one that is not valid text makes the server refuse to start, with a message that says why."),
        ]),
        section("not", "What it is not", vec![
            para("It is not a login system, and there is no API for storing data in a session yet. For sign-in, use your own cookie, checked in a `middleware.rs`."),
        ]),
    ])
}
