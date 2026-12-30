# Scoop manifest

`agentdisk.json` installs the Windows archive of the latest release. The version and hash match
the v0.4.1 release `SHA256SUMS.txt`.

Install straight from this repository:

```powershell
scoop install https://raw.githubusercontent.com/laaielichter/Agentdisk/main/packaging/scoop/agentdisk.json
```

`scoop checkup` / `scoop update` uses the `checkver` and `autoupdate` fields for later releases.

## New release

Update `version`, the `url`, `hash` and `extract_dir` in `architecture.64bit`, and the version in
`autoupdate`. The hash comes from the release `SHA256SUMS.txt`.
