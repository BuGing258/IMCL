fn main() {
    // 微软登录的 Client ID 在打包时编进程序，不放进仓库：
    // 优先用环境变量 IMCL_MS_CLIENT_ID，没有就读 src-tauri/ms-client-id.txt（已在 .gitignore 里）。
    // 都没有的话为空，启动器里显示「Client ID 设置」让用户自己填。
    println!("cargo:rerun-if-env-changed=IMCL_MS_CLIENT_ID");
    println!("cargo:rerun-if-changed=ms-client-id.txt");
    let id = std::env::var("IMCL_MS_CLIENT_ID")
        .ok()
        .or_else(|| std::fs::read_to_string("ms-client-id.txt").ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=IMCL_MS_CLIENT_ID={id}");
    tauri_build::build()
}
