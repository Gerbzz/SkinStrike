//! Embeds the application icon and version info into the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=../../assets/branding/SkinStrike.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let candidate = std::env::var_os("CARGO_FEATURE_SKINSTRIKE_CANDIDATE").is_some();
        let mut res = winresource::WindowsResource::new();
        let (icon, product, description) = if candidate {
            ("../../assets/branding/SkinStrike.ico", "SkinStrike", "SkinStrike 3D texture painter")
        } else {
            ("assets/icon.ico", "SubCraft", "SubCraft texture painter")
        };
        res.set_icon(icon).set("ProductName", product).set("FileDescription", description);
        // The approved candidate must not silently ship without its Windows icon.
        // Feature-off donor builds retain their existing missing-SDK warning behavior.
        if let Err(e) = res.compile() {
            if candidate {
                eprintln!("embedding SkinStrike Windows icon failed: {e}");
                std::process::exit(1);
            }
            println!("cargo:warning=could not embed the Windows icon: {e}");
        }
    }
}
