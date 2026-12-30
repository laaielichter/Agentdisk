# Arch User Repository PKGBUILD

`PKGBUILD` packages the static x86_64 Linux release of agentdisk. The version and checksum
match the v0.4.1 release and its `SHA256SUMS.txt`.

## Publishing

The AUR package is maintained under the contributor's own AUR account. Upload `PKGBUILD` and
the generated `.SRCINFO` (`makepkg --printsrcinfo > .SRCINFO`) to the AUR, then add the
`paru -S agentdisk` command to the README with the maintainer.

## New release

1. Change `pkgver`.
2. Replace `sha256sums` with the `x86_64-unknown-linux-musl` line from the release `SHA256SUMS.txt`.
3. Run `updpkgsums` and `makepkg -si`, then `.SRCINFO` with `makepkg --printsrcinfo > .SRCINFO`.
