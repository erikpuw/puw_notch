# Security policy

## Supported versions

Fixes go into the [latest release](https://github.com/erikpuw/puw_notch/releases/latest). Older versions are not patched, so please check that the problem still happens there.

## Reporting a vulnerability

Please do not open a public issue, discussion or pull request.

[Report it privately on GitHub](https://github.com/erikpuw/puw_notch/security/advisories/new), or open the repository's Security tab and choose "Report a vulnerability". Only you and the maintainer can see the report.

Please include:

- the PUW Notch version and your Windows version
- the steps to reproduce the problem
- what an attacker could do with it

Remove passwords, tokens and personal data from logs and screenshots before you attach them.

## Areas of interest

- Approve on the notch: anything that answers a permission prompt without the user, or shows a different action from the one being approved
- LocalSend: receiving files or text from other devices on the network
- Connect AI apps: changes to the config files of Claude, Codex or Antigravity
- The installer, the uninstaller and the Start with Windows task, which can run as administrator

The missing code signature and the Windows SmartScreen warning are already known. The [README](README.md#install) explains them.
