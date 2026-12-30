# Homebrew formula

`agentdisk.rb` installs the prebuilt release archive for macOS and Linux.
The version and SHA-256 values match the v0.4.1 release and its `SHA256SUMS.txt`.

## Publishing

Create a tap repository `laaielichter/homebrew-tap` and copy `agentdisk.rb` to
`Formula/agentdisk.rb` there. Then `brew install laaielichter/tap/agentdisk` works.

## New release

1. Change `version` in `agentdisk.rb`.
2. Replace the version in the four URLs and update the four `sha256` values from the
   release `SHA256SUMS.txt`.
3. Run `brew install --build-from-source ./Formula/agentdisk.rb` (or from the tap) and
   `brew test agentdisk`.
