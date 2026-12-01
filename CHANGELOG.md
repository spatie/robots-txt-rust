# Changelog

All notable changes to `spatie-robots-txt` will be documented in this file.

## 1.0.3 - 2026-12-01

- Match URLs with an empty path against `/`, including URLs with a query string, so root rules cannot be bypassed by omitting the slash.
- Select robots.txt rules without allocating intermediate lists.

## 1.0.2 - 2026-11-30

- Update dependencies and use reqwest's renamed rustls feature.
- Public type change: `Error::Http` and its `From` conversion now use `reqwest::Error` from reqwest 0.13 instead of 0.12. Callers naming that error type must update their reqwest dependency.

## 1.0.1 - 2026-11-24

- Explain loading failures and parser behavior in the usage guide.

## 1.0.0 - 2026-11-24

- Port robots.txt rules, user-agent matching, crawl delays and disallow reasons.
- Parse robots meta tags and global or scoped X-Robots-Tag headers.
- Check pages with automatic robots.txt discovery or a custom source.
- Verify behavior against PHP-generated fixtures and local HTTP responses.
