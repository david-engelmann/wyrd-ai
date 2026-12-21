# Security Policy

## Scope

`wyrd` is an open-source research benchmark designed to measure data-poisoning dose-response curves using synthetic canaries and controlled local or owner-account experiments.

## Safe Use and Dual-Use Rules

- Every payload in this repository is synthetic. Do not submit PRs containing real secrets, private user data, live exploits, or unapproved third-party targets.
- Do not upload or link poisoned model weights publicly.
- See [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) for payload publication boundaries and the 90-day coordinated disclosure embargo policy covering third-party live systems.

## Reporting a Vulnerability

If you discover a security defect in `wyrd`'s own code (e.g., seal bypass, parser crash in `wyrd-graph::planetoid`, spend-ceiling bypass in `wyrd-providers`), or a live third-party vulnerability surfaced by running `wyrd`, please report it privately to the repository maintainer via GitHub Security Advisories on `https://github.com/david-engelmann/wyrd-ai` rather than opening a public issue.
