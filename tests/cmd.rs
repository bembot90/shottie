//! The transcript cases under `tests/cmd/`: what a script sees, checked by
//! `trycmd` against the built binary (`tests/cmd/README.md`).

#[test]
fn transcripts() {
    trycmd::TestCases::new()
        .register_bin(
            "shottie",
            std::path::Path::new(env!("CARGO_BIN_EXE_shottie")),
        )
        .case("tests/cmd/*/*.md");
}
