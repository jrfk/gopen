class Gopen < Formula
  desc "Open Google Cloud Console services from CLI"
  homepage "https://github.com/jrfk/gopen"
  version "0.1.0"

  on_macos do
    depends_on arch: :arm64
    url "https://github.com/jrfk/gopen/releases/download/v0.1.0/gopen-macos-arm64.tar.gz"
    sha256 "REPLACE_ME"
  end

  on_linux do
    depends_on arch: :x86_64
    url "https://github.com/jrfk/gopen/releases/download/v0.1.0/gopen-linux-x86_64.tar.gz"
    sha256 "REPLACE_ME"
  end

  def install
    bin.install "gopen"
  end

  test do
    system "#{bin}/gopen", "--version"
  end
end
