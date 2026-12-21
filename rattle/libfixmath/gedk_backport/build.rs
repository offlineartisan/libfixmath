use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_RATTLE");
    if env::var_os("CARGO_FEATURE_RATTLE").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir
        .join("../../..")
        .canonicalize()
        .expect("resolve repo root");
    let proto_dir = repo_root.join("prototypes");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    for rel in [
        "libfixmath/src/lib.rt",
        "libfixmath/base/src/lib.rt",
        "libfixmath/opt/src/lib.rt",
    ] {
        println!("cargo:rerun-if-changed={}", proto_dir.join(rel).display());
    }

    // Build BOTH the library proof targets and the joined shared object.
    let status = Command::new("bazel")
        .current_dir(&proto_dir)
        .args([
            "build",
            "//libfixmath/base:libfixmath_base",
            "//libfixmath/opt:libfixmath_opt",
            "//libfixmath:libfixmath_bridge",
            "//libfixmath:liblibfixmath_rattle.so",
        ])
        .status()
        .expect("invoke bazel build //libfixmath targets");
    assert!(status.success(), "bazel build //libfixmath targets failed");

    let built_so = proto_dir.join("bazel-bin/libfixmath/liblibfixmath_rattle.so");
    let staged_so = out_dir.join("liblibfixmath_rattle.so");
    let _ = fs::remove_file(&staged_so);
    fs::copy(&built_so, &staged_so).expect("copy liblibfixmath_rattle.so");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=dylib=libfixmath_rattle");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", out_dir.display());
}
