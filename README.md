# Parse `robots.txt`, `robots` meta and headers

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-robots-txt.svg?style=flat-square)](https://crates.io/crates/spatie-robots-txt)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/robots-txt-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/robots-txt-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/robots-txt-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-robots-txt.svg?style=flat-square)](https://crates.io/crates/spatie-robots-txt)

Determine whether a page may be crawled using robots.txt rules, robots meta tags and X-Robots-Tag headers.

```rust
use spatie_robots_txt::RobotsTxt;

let robots_txt = RobotsTxt::new("
  User-agent: *
  Disallow: /admin
  Crawl-delay: 1.5
");

robots_txt.allows_for("/admin", "google"); // false
robots_txt.why_disallows("/admin", "google"); // Some(reasons), user_agent is "*"
robots_txt.crawl_delay(); // Some("1.5")
# assert!(!robots_txt.allows_for("/admin", "google"));
# assert_eq!(robots_txt.why_disallows("/admin", "google").unwrap()[0].user_agent, "*");
# assert_eq!(robots_txt.crawl_delay(), Some("1.5"));
```

## Support us

[<img src="https://spatie.be/github-ad-image/robots-txt-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/robots-txt-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/robots-txt-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-robots-txt
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Brent Roose](https://github.com/brendt)
- [All contributors](https://github.com/spatie/robots-txt-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/robots-txt-rust/blob/main/LICENSE.md).
