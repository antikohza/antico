use std::io::Write;
use std::path::PathBuf;

use flate2::write::ZlibEncoder;
use flate2::Compression;
use sha2::{Digest, Sha256};

const OLE_MSI_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let candidate = if target_os == "windows" {
        manifest_dir.join("../target/x86_64-pc-windows-msvc/release/antico.exe")
    } else {
        manifest_dir.join("../target/release/antico")
    };

    let app_candidate = if target_os == "windows" {
        manifest_dir.join("../desktop-app/target/x86_64-pc-windows-msvc/release/antico-app.exe")
    } else {
        manifest_dir.join("../desktop-app/target/release/antico-app")
    };

    let ts_msi = manifest_dir.join("assets/tailscale-amd64.msi");

    println!("cargo:rerun-if-changed={}", candidate.display());
    println!("cargo:rerun-if-changed={}", app_candidate.display());
    println!("cargo:rerun-if-changed={}", ts_msi.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=ANTICO_EMBED_AUTHKEY");
    println!("cargo:rerun-if-env-changed=ANTICO_EMBED_HUB_LOGIN");
    println!("cargo:rerun-if-env-changed=ANTICO_EMBED_TAILNET");
    println!("cargo:rerun-if-env-changed=ANTICO_UPDATE_REPO");

    let embedded_auth_key = std::env::var("ANTICO_EMBED_AUTHKEY")
        .unwrap_or_default()
        .trim()
        .to_string();
    let embedded_hub_login = std::env::var("ANTICO_EMBED_HUB_LOGIN")
        .unwrap_or_default()
        .trim()
        .to_string();
    let embedded_tailnet = std::env::var("ANTICO_EMBED_TAILNET")
        .unwrap_or_default()
        .trim()
        .trim_matches('.')
        .to_string();
    let embedded_update_repo = std::env::var("ANTICO_UPDATE_REPO")
        .unwrap_or_default()
        .trim()
        .trim_matches('/')
        .to_string();

    let zlib_out = out_dir.join("antico.payload.zlib");
    let meta_out = out_dir.join("payload_meta.rs");

    let mut meta = String::new();

    if candidate.is_file() {
        let raw = std::fs::read(&candidate).expect("failed to read antico payload binary");
        let mut hasher = Sha256::new();
        hasher.update(&raw);
        let sha = hex::encode(hasher.finalize());

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&raw).expect("zlib compression failed");
        let compressed = encoder.finish().expect("zlib finish failed");
        std::fs::write(&zlib_out, &compressed).expect("failed to write compressed payload");

        meta.push_str(&format!(
            "pub const PAYLOAD_PRESENT: bool = true;\n\
             pub const PAYLOAD_RAW_LEN: usize = {};\n\
             pub const PAYLOAD_SHA256: &str = {:?};\n\
             pub const PAYLOAD_ZLIB: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/antico.payload.zlib\"));\n",
            raw.len(),
            sha
        ));
    } else if target_os == "windows" {
        panic!(
            "Windows payload binary not found at {}. Build it first with:\n\
             RUSTFLAGS=\"-C target-feature=+crt-static\" cargo xwin build --release --target x86_64-pc-windows-msvc",
            candidate.display()
        );
    } else {
        std::fs::write(&zlib_out, []).expect("failed to write empty payload");
        meta.push_str(
            "pub const PAYLOAD_PRESENT: bool = false;\n\
             pub const PAYLOAD_RAW_LEN: usize = 0;\n\
             pub const PAYLOAD_SHA256: &str = \"\";\n\
             pub const PAYLOAD_ZLIB: &[u8] = &[];\n",
        );
    }

    let app_zlib_out = out_dir.join("antico-app.payload.zlib");
    if app_candidate.is_file() {
        let raw = std::fs::read(&app_candidate).expect("failed to read antico-app payload binary");
        let mut hasher = Sha256::new();
        hasher.update(&raw);
        let sha = hex::encode(hasher.finalize());

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
        encoder
            .write_all(&raw)
            .expect("zlib compression failed for antico-app");
        let compressed = encoder.finish().expect("zlib finish failed for antico-app");
        std::fs::write(&app_zlib_out, &compressed)
            .expect("failed to write compressed antico-app payload");

        meta.push_str(&format!(
            "pub const APP_PAYLOAD_PRESENT: bool = true;\n\
             pub const APP_PAYLOAD_RAW_LEN: usize = {};\n\
             pub const APP_PAYLOAD_SHA256: &str = {:?};\n\
             pub const APP_PAYLOAD_ZLIB: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/antico-app.payload.zlib\"));\n",
            raw.len(),
            sha
        ));
    } else if target_os == "windows" {
        panic!(
            "Windows employee app payload not found at {}. Build it first with:\n\
             cd desktop-app && RUSTFLAGS=\"-C target-feature=+crt-static\" cargo xwin build --release --target x86_64-pc-windows-msvc",
            app_candidate.display()
        );
    } else {
        std::fs::write(&app_zlib_out, []).expect("failed to write empty antico-app payload");
        meta.push_str(
            "pub const APP_PAYLOAD_PRESENT: bool = false;\n\
             pub const APP_PAYLOAD_RAW_LEN: usize = 0;\n\
             pub const APP_PAYLOAD_SHA256: &str = \"\";\n\
             pub const APP_PAYLOAD_ZLIB: &[u8] = &[];\n",
        );
    }

    if target_os == "windows" {
        if !ts_msi.is_file() {
            panic!(
                "Tailscale MSI not found at {}. Download the latest amd64 MSI into setup/assets/tailscale-amd64.msi first.",
                ts_msi.display()
            );
        }
        let msi_bytes = std::fs::read(&ts_msi).expect("failed to read tailscale-amd64.msi");
        if msi_bytes.len() < OLE_MSI_MAGIC.len() || msi_bytes[..OLE_MSI_MAGIC.len()] != OLE_MSI_MAGIC {
            panic!(
                "Tailscale MSI at {} does not have valid OLE/MSI magic bytes.",
                ts_msi.display()
            );
        }
        let mut hasher = Sha256::new();
        hasher.update(&msi_bytes);
        let msi_sha = hex::encode(hasher.finalize());

        meta.push_str(&format!(
            "pub const TAILSCALE_MSI_PRESENT: bool = true;\n\
             pub const TAILSCALE_MSI_LEN: usize = {};\n\
             pub const TAILSCALE_MSI_SHA256: &str = {:?};\n\
             pub const TAILSCALE_MSI_BYTES: &[u8] = include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/tailscale-amd64.msi\"));\n",
            msi_bytes.len(),
            msi_sha
        ));
    } else {
        meta.push_str(
            "pub const TAILSCALE_MSI_PRESENT: bool = false;\n\
             pub const TAILSCALE_MSI_LEN: usize = 0;\n\
             pub const TAILSCALE_MSI_SHA256: &str = \"\";\n\
             pub const TAILSCALE_MSI_BYTES: &[u8] = &[];\n",
        );
    }

    meta.push_str(&format!(
        "pub const EMBEDDED_AUTH_KEY: &str = {:?};\n\
         pub const EMBEDDED_HUB_LOGIN: &str = {:?};\n\
         pub const EMBEDDED_TAILNET: &str = {:?};\n\
         pub const EMBEDDED_UPDATE_REPO: &str = {:?};\n",
        embedded_auth_key, embedded_hub_login, embedded_tailnet, embedded_update_repo
    ));

    std::fs::write(&meta_out, meta).expect("failed to write payload_meta.rs");
}
