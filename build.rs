fn main() {
    let mut b = cc::Build::new();
    b.cpp(true).std("c++20").flag("-fPIC").flag("-g0");
    for name in ["Qt6Widgets", "Qt6Network", "Qt6DBus"] {
        for p in pkg_config::probe_library(name).unwrap().include_paths {
            b.include(p);
        }
    }
    for name in ["KWindowSystem", "KGlobalAccel"] {
        b.include(format!("/usr/include/KF6/{name}"));
        println!("cargo:rustc-link-lib=KF6{}", &name[1..]);
    }
    println!("cargo:rustc-link-lib=LayerShellQtInterface");
    println!("cargo:rerun-if-changed=crates/nova-renderer/ui.cpp");
    println!("cargo:rerun-if-changed=crates/nova-settings/settings.hpp");
    println!("cargo:rerun-if-changed=crates/nova-wayland/layer.hpp");
    b.file("crates/nova-renderer/ui.cpp").compile("nova_ui");
}
