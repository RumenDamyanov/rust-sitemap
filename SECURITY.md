# Security Policy

## Reporting a vulnerability

Email security reports to **security@rumenx.com**. Please do not open a public GitHub issue for an unpublished vulnerability.

Include what you observed, how to reproduce it, and the version you used. You should receive a first reply within two business days.

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.x   | Yes       |

## What this crate does

`rumenx-sitemap` turns values you already have into XML, text, or HTML. It does not fetch URLs, and it does not serve HTTP. The caller decides where the document goes.

URLs are checked as absolute `http` or `https` values before they are stored. Text written into XML and HTML is escaped. That does not replace output checks in the application that serves the file.

Keep dependencies current with `make audit` and the Dependabot pull requests.
