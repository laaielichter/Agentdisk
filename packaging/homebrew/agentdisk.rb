class Agentdisk < Formula
  desc "Disk cleanup for AI coding agents, with undo"
  homepage "https://github.com/laaielichter/Agentdisk"
  version "0.4.1"
  license "MIT"

  on_mac do
    if Hardware::CPU.arm?
      url "https://github.com/laaielichter/Agentdisk/releases/download/v0.4.1/agentdisk-v0.4.1-aarch64-apple-darwin.tar.gz"
      sha256 "bca22990a31167090a0f926e3ac5d25807c094725a27735320b98dcc6088fcc0"
    else
      url "https://github.com/laaielichter/Agentdisk/releases/download/v0.4.1/agentdisk-v0.4.1-x86_64-apple-darwin.tar.gz"
      sha256 "7798201d8b6bf38fb9b7cd9b9e0269b31115100565a978bf26e2e1da817843f2"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/laaielichter/Agentdisk/releases/download/v0.4.1/agentdisk-v0.4.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "a30b6a30a4c7700e98b18dd6519071a92a112d00bb38c893458fb91b684bdca3"
    else
      url "https://github.com/laaielichter/Agentdisk/releases/download/v0.4.1/agentdisk-v0.4.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "e722e14739970e2a52e9eb99d8c61354eb8656c09316df1326deee52f6463ee4"
    end
  end

  def install
    bin.install Dir["**/agentdisk"].first
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/agentdisk --version")
  end
end
