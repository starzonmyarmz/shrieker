cask "shrieker" do
  version "@VERSION@"
  sha256 "@SHA256:shrieker-@VERSION@.zip@"

  url "https://github.com/starzonmyarmz/shrieker/releases/download/v#{version}/shrieker-#{version}.zip"
  name "Shrieker"
  desc "Guitar feedback that blooms, chirps, squabbles and jumps harmonics."
  homepage "https://github.com/starzonmyarmz/shrieker"

  vst3_plugin "macOS/Shrieker.vst3"
  artifact "macOS/Shrieker.clap", target: "~/Library/Audio/Plug-Ins/CLAP/Shrieker.clap"

  preflight_steps do
    run "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "{{staged_path}}"]
  end
end
