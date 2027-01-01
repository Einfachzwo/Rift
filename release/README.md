# Rift releases

## Verify a download

For the normal install, choose **Windows 11 x64 installer** on the [latest release](https://github.com/Einfachzwo/Rift/releases/latest). The other EXE is an app-only update. It needs the files that setup places next to Rift.

To compare the installer with the **SHA256SUMS** entry, use PowerShell in your download folder. Change the version for a different release.

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\Rift-0.3.1-Setup.exe
```

For a signature check, download **SHA256SUMS** and **SHA256SUMS.sig** into the same folder as the installer. Keep the original file names. From a trusted copy of the Rift source tree, run this command in Windows PowerShell 7.2 or newer.

```powershell
./release/Test-Release.ps1 -Directory "$HOME\Downloads" -Version 0.3.1 -SetupOnly
```

Omit `-SetupOnly` to check all six release files together. The verifier reads local files without running them. The detached signature covers the exact bytes of SHA256SUMS, including LF endings. It uses ECDSA P-256 with SHA-256 and a 64-byte IEEE P1363 signature. The SHA-256 fingerprint of the decoded [public key](../update-public.hex) is `301db250cb38e0a08ef741cf4e5e328258f4f9d1a71ec780511acd761e55230b`. This signature is independent of Windows Authenticode.

## Standard for every stable release

1. Write release notes in English. Copy [TEMPLATE.md](TEMPLATE.md) to `release/vX.Y.Z.md` and use the [first release](v0.3.1.md) as a worked example. Put the version and most useful change in the title. Make the first link the versioned Windows installer.
2. Explain how existing users upgrade. Group real changes under **What's new** and **Fixed**. Keep **Known issues** specific and include workarounds. Remove empty sections. Credit people who contributed to the release, retain the AI disclosure, and link the actual comparison, issues and pull requests.
3. Build from the reviewed commit. Keep the version in Cargo.toml, Cargo.lock, app resources, installer and tag consistent. Follow the [setup build and test checklist](../installer/README.md). Check the public build for local paths. Never publish a profile, a clip, a raw test log, private keys or credentials.
4. Sign the app update and checksum list using the publisher's existing Windows account. The private key stays in Windows. The installer, app update, signed update manifest, smoke test report and both checksum files are the only six uploads. GitHub provides source archives separately.

## Prepare and inspect the files

Use an isolated Windows test installation from the exact setup being released. Quit the test copy before preparing its package. In a fresh checkout built with the default public build paths, use

```powershell
$binary = (Resolve-Path ./target/public/release/rift.exe).Path
$version = (Get-Item -LiteralPath $binary).VersionInfo.FileVersion
$setup = (Resolve-Path "./target/public/installer/Rift-$version-Setup.exe").Path
$installed = Join-Path $env:LOCALAPPDATA 'Programs\Rift\Rift.exe'
$release = ./release/Prepare-Release.ps1 -Binary $binary -Installer $setup -InstalledApp $installed -OutDir "$PWD/artifacts/v$version"
$release.Title
$release.Body
$release.Assets
```

This step stays local. It checks the test installation, validates the paired update in Rift, builds the small `smoke-test.json` report from checks it performed and verifies the signed checksums. The updater expects `Rift-X.Y.Z-windows-x64.exe` and `Rift-X.Y.Z-windows-x64.json` with these exact names. Keep the setup file separate.

## Review on GitHub

Push the reviewed commit to main. Check the branch, tag, repository and version before using the GitHub CLI. Use the same PowerShell session for the commands below.

```powershell
$repo = 'Einfachzwo/Rift'
$commit = git rev-parse HEAD
if ($LASTEXITCODE -or (git status --porcelain)) { throw 'Review the working tree first.' }
$remote = gh api "repos/$repo/git/ref/heads/main" --jq .object.sha
if ($LASTEXITCODE -or $remote -cne $commit) { throw 'Push the reviewed commit first.' }
$notes = Join-Path $release.Directory '../release-notes.md'
[IO.File]::WriteAllText($notes, $release.Body)
$uploads = foreach ($item in $release.Assets.GetEnumerator()) {
    $label = $item.Value
    if ($item.Key.StartsWith('Rift-')) { $label += ' · ' + $item.Key }
    (Join-Path $release.Directory $item.Key) + '#' + $label
}
gh release create $release.Tag @uploads --repo $repo --draft --target $commit --title $release.Title --notes-file $notes
if ($LASTEXITCODE) { throw 'Inspect the draft before retrying.' }
gh release view $release.Tag --repo $repo --json name,tagName,isDraft,isPrerelease,targetCommitish,assets,body
```

Review the draft. Confirm the installer link, all six labels and names, file lengths and SHA-256 digests against the local files, and the exact target commit. Check that the tag is new and no other release is being edited. Publish only after approval.

```powershell
gh release edit $release.Tag --repo $repo --draft=false --latest
```

Check the public release page and the API's `releases/latest` response without signing in. Download the six assets again, run `Test-Release.ps1` on those downloads, and run the installed Rift with `--verify-update "<download folder>"` and `--check-updates`. The current version should report `current`. A push to main or a tag alone does not deliver an update. Use a new version for any replacement binary.
