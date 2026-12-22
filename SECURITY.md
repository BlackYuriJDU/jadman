# Security Policy

JADMan downloads files from untrusted sources and runs resolver plugins that
handle third-party API keys, so security reports are taken seriously.

## Reporting a vulnerability

- Preferred: use GitHub's private vulnerability reporting for this repository
  (Security tab -> "Report a vulnerability").
- Otherwise, open a regular issue that says only that you have a security
  report and asks for a private channel. **Do not put the details, and never
  any real API keys/tokens, in a public issue.**

## Rules for reports and reproductions

- Never attach real debrid/host API keys, auth tokens, cookies, or private
  download URLs — to issues, PRs, or reports.
- Reproduce with dummy data: a placeholder API key and canned/local responses.

## Scope

In scope: the daemon, TUI/CLI, download handling (paths, redirects, segment
assembly), plugin sandbox/resolvers, and release/install integrity for
snowfox-rubait/jadman. Out of scope: vulnerabilities in upstream
dependencies or hoster/debrid services (report those upstream too).
