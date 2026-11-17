pub fn middleware(request: Request) -> Next {
    let asked = if request.target().starts_with('/') { request.target() } else { request.path() };
    Next::redirect(&to(asked))
}
