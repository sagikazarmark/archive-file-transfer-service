{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  languages.rust = {
    enable = true;
    channel = "stable";
    # components = [
    #   "rustc"
    #   "cargo"
    #   "rust-std"
    # ];
  };
}
