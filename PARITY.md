---
title: Internal parser comparison
weight: 7
---

The reference is [spatie/robots-txt at 91e181b](https://github.com/spatie/robots-txt/tree/91e181b9dafbb8803f00ae4e8bd7bb46f6f1f509), including the 2.6.1 and 2.6.2 parser fixes. The PHP package has a README rather than a separate documentation guide. The introduction and usage examples follow that README, with the parser details documented here and in the API reference.

## Feature parity

- **Robots.txt rules:** Literal robots.txt, grouped agents, wildcard/anchored paths, queries and longest-rule precedence use `RobotsTxt::new`, `create`, `allows` and `allows_for`. Verified with PHP-generated rule fixtures.
- **Agent matching:** Exact/partial matches and include/ignore global group use consuming snake_case setters. All four mode combinations are verified against PHP.
- **Crawl delays:** Fractions and global fallback use `crawl_delay` and `crawl_delay_for`, returning `Option<&str>`. Verified with PHP-generated delay fixtures.
- **Disallow reasons:** Original agent and path use `why_disallows`, returning `Option<Vec<Disallow>>`. Verified with PHP-generated reason fixtures.
- **Meta tags:** The first robots meta tag and noindex/nofollow use `RobotsMeta`. Verified with PHP HTML files and syntax-edge fixtures.
- **Headers:** Global/scoped/repeated X-Robots-Tag and `none` use `RobotsHeaders`. Verified with PHP-generated header fixtures and real loopback responses.
- **Source loading:** Loading and failure policies use `read_from` and `try_read_from`. Verified with local-file and real loopback HTTP tests.
- **Combined checks:** Default robots.txt discovery, custom source, user agent and combined index/follow checks use `Robots`. Verified with real loopback HTTP tests, including denied-request short-circuiting.

The checked-in expectations are produced by `tests/generate-fixtures.php`, not by the Rust implementation. The normal Rust test suite needs no PHP installation or running web server. Run that generator with the pinned reference installed when refreshing fixtures. See [testing](docs/testing.md) for Rust checks. The parser fixture checks execute locally and in CI; network examples marked `no_run` compile without contacting public sites.

## Rust differences

- Optional user-agent arguments become separate methods: `allows_for`, `may_index_for`, `crawl_delay_for` and header predicates ending in `_for`. `Robots::create()` takes no arguments; configure `.user_agent("UserAgent007")` afterward.
- `RobotsTxt::new` and `create` always parse literal content. PHP's `create` guesses whether a string is a robots.txt URL. Rust requires `read_from` for loading. `Robots::with_txt` takes a parsed value; `with_txt_from` takes a source string.
- Fields that would invalidate parsed state are private. Read original content through `content()`. Rust constructors and consuming setters prevent accidentally discarding updated configuration.
- Recoverable page, HTML and header loading failures return `Error` instead of exceptions. `RobotsTxt::read_from` deliberately retains PHP's fail-open policy; `try_read_from` adds explicit error handling.
- Sources are local paths or HTTP(S) URLs, not PHP stream wrappers. Local text must be UTF-8. HTTP text uses reqwest's decoding. Rustls validates HTTPS certificates. Redirect handling uses the final response's headers rather than PHP's accumulated redirect-header array, follows at most ten redirects and applies a 60-second whole-request timeout.
- Lines use platform-independent LF/CRLF/CR handling and strip trailing comments, matching PHP 2.6.1 and later.
- The unused PHP `WhyDisallows` wrapper and unused static cache are not reproduced. The actual `whyDisallows` method returns a list; Rust returns that list directly inside `Option`.

Product-token group selection, repeated-group merging, and normalized diagnostic reasons match PHP 2.6.2. Both Allow and Disallow rules come from the selected group. The PHP package's observable parsing quirks are retained: substring directive detection, literal-prefix diagnostic reasons, and the restricted meta-tag syntax. Unsupported robots.txt directives can also produce literal rule entries through PHP's fixed-offset parser. This crate is a compatibility port, not a replacement interpretation of RFC 9309.
