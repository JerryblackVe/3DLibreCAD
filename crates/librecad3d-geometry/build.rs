// SPDX-License-Identifier: MPL-2.0
use std::{env, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command.status().expect("native build tool unavailable");
    assert!(status.success(), "native build failed: {command:?}");
}

fn main() {
    let target = env::var("TARGET").expect("TARGET");
    let host = env::var("HOST").expect("HOST");
    assert!(
        target == host && target == "x86_64-unknown-linux-gnu",
        "OCCT probe supports native Linux x86-64 only"
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let object = out.join("occt_probe.o");
    let archive = out.join("liblibrecad3d_occt_probe.a");
    println!("cargo:rerun-if-changed=native/occt_probe.cpp");
    println!("cargo:rerun-if-changed=build.rs");

    run(Command::new("c++")
        .args(["-std=c++17", "-fPIC", "-Wall", "-Wextra", "-isystem"])
        .arg("/usr/include/opencascade")
        .args(["-c", "native/occt_probe.cpp", "-o"])
        .arg(&object));
    run(Command::new("ar").arg("crs").arg(&archive).arg(&object));

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=librecad3d_occt_probe");
    for library in [
        "TKMesh",
        "TKPrim",
        "TKTopAlgo",
        "TKBRep",
        "TKGeomAlgo",
        "TKGeomBase",
        "TKG3d",
        "TKG2d",
        "TKMath",
        "TKernel",
        "stdc++",
    ] {
        println!("cargo:rustc-link-lib=dylib={library}");
    }
}
