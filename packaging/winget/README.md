# winget manifests

The three manifest files for version 0.4.1 live under
`manifests/l/laaielichter/Agentdisk/0.4.1/`.

## Publishing

Fork `microsoft/winget-pkgs`, copy the `manifests/l/laaielichter/Agentdisk/0.4.1/` folder there and
open a pull request. After validation, `winget install laaielichter.Agentdisk` works.

## New release

1. Create the new version folder and update every `PackageVersion` and `PackageVersion`-based value.
2. Update `InstallerUrl`, `InstallerSha256` and `RelativeFilePath` in the installer manifest from the
   release and its `SHA256SUMS.txt`.
3. Validate with `winget validate --manifest manifests/l/laaielichter/Agentdisk/<version>`.
