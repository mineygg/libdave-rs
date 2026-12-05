fn main() {
    napi_build::setup();

    // Hide the statically linked OpenSSL/C++ symbols from the addon's dynamic symbol table:
    // smaller binary, and no clashes with the OpenSSL that Node itself ships.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-cdylib=-Wl,--exclude-libs,ALL");
    }
}
