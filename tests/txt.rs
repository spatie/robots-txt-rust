//! Public rule-selection and precedence behavior.

use spatie_robots_txt::RobotsTxt;

#[test]
fn absolute_urls_without_a_path_match_the_root_and_preserve_the_query() {
    let robots = RobotsTxt::new("User-agent: *\nDisallow: /$");
    for url in [
        "https://example.com",
        "https://example.com/",
        "https://example.com#fragment",
        "//example.com",
    ] {
        assert!(!robots.allows(url), "{url}");
    }
    assert!(robots.allows("https://example.com/child"));
    assert!(robots.allows("https://example.com?query=1"));

    let robots = RobotsTxt::new("User-agent: *\nDisallow: /?query=1$");
    assert!(!robots.allows("https://example.com?query=1#fragment"));
    assert!(!robots.allows("https://example.com/?query=1"));
    assert!(robots.allows("https://example.com?query=2"));
    assert!(robots.allows("https://example.com"));
}

#[test]
fn an_exact_agent_can_use_global_allows_without_global_disallows() {
    let robots = RobotsTxt::new(
        "User-agent: *\nDisallow: /global\nAllow: /private/public\n\
         User-agent: bot\nDisallow: /private",
    );

    assert!(robots.allows_for("/global", " BOT "));
    assert!(!robots.allows_for("/private", "bot"));
    assert!(robots.allows_for("/private/public", "bot"));
    assert!(
        !robots
            .ignore_global_group()
            .allows_for("/private/public", "bot")
    );
}

#[test]
fn partial_matching_combines_agent_rules_and_optional_global_rules() {
    let robots = RobotsTxt::new(
        "User-agent: *\nDisallow: /global\nUser-agent: bot\nDisallow: /private\n\
         User-agent: crawler\nDisallow: /archive",
    )
    .with_partial_matches();

    assert!(!robots.allows_for("/private", "crawler bot/1.0"));
    assert!(!robots.allows_for("/archive", "crawler bot/1.0"));
    assert!(!robots.allows_for("/global", "crawler bot/1.0"));
    assert!(
        robots
            .ignore_global_group()
            .allows_for("/global", "crawler bot/1.0")
    );
}

#[test]
fn the_longest_matching_rule_wins_and_an_allow_wins_a_tie() {
    let robots = RobotsTxt::new(
        "User-agent: *\nDisallow: /files/\nAllow: /files/*.html$\n\
         Disallow: /files/private/*\nAllow: /files/private/public",
    );

    assert!(robots.allows("/files/report.html"));
    assert!(!robots.allows("/files/report.html?download=1"));
    assert!(!robots.allows("/files/private/report.html"));
    assert!(robots.allows("/files/private/public"));

    let robots = RobotsTxt::new("User-agent: *\nDisallow: /abc/\nAllow: /ab*/");
    assert!(robots.allows("/abc/page"));
}
