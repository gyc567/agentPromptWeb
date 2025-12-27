# Replit Nix 配置文件
# 确保 Rust 和必要依赖正确安装

{ pkgs }: {
  deps = [
    pkgs.rustc
    pkgs.cargo
    pkgs.pkg-config
    pkgs.openssl
    pkgs.sqlite
    pkgs.openssl.dev
  ];
  
  # 环境变量
  env = {
    RUST_BACKTRACE = "1";
    PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
  };
}