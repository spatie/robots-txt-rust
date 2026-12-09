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
fn an_exact_group_does_not_inherit_global_allows() {
    let robots = RobotsTxt::new(
        "User-agent: *\nDisallow: /global\nDisallow: /private\nAllow: /private/public\n\
         User-agent: bot\nDisallow: /private",
    );

    assert!(robots.allows_for("/global", " BOT "));
    assert!(!robots.allows_for("/private", "bot"));
    assert!(!robots.allows_for("/private/public", "bot"));
    assert!(!robots.allows_for("/private", "unknown"));
    assert!(robots.allows_for("/private/public", "unknown"));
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

#[test]
fn product_tokens_match_versioned_headers_and_group_names() {
    for group in ["GPTBot", "GPTBot/1.0"] {
        let robots = RobotsTxt::new(format!(
            "User-agent: *\nDisallow: /admin/\n\nUser-agent: {group}\nDisallow: /private/\nCrawl-delay: 10\n"
        ));
        for agent in ["GPTBot", " GPTBOT/2.0 (+https://example.com/bot) "] {
            assert!(!robots.allows_for("/private/page", agent));
            assert!(robots.allows_for("/admin/page", agent));
            assert_eq!(robots.crawl_delay_for(agent), Some("10"));
            let reasons = robots.why_disallows("/private/page", agent).unwrap();
            assert_eq!(reasons.len(), 1);
            assert_eq!(reasons[0].user_agent, "gptbot");
            assert_eq!(reasons[0].base_path, "/private/");
        }
        assert!(
            robots
                .with_partial_matches()
                .why_disallows("/private/page", "GPTBot/2.0")
                .is_some()
        );
    }
}

#[test]
fn product_tokens_keep_punctuated_agents_distinct() {
    let robots = RobotsTxt::new(
        "User-agent: Bot.One\nDisallow: /one/\nCrawl-delay: 3\n\nUser-agent: Bot.Two\nDisallow: /two/\nCrawl-delay: 7\n",
    );
    for (agent, denied, allowed, delay) in [
        (
            "BOT.ONE/1.0 (+https://example.com)",
            "/one/page",
            "/two/page",
            "3",
        ),
        ("Bot.Two/2.0", "/two/page", "/one/page", "7"),
    ] {
        assert!(!robots.allows_for(denied, agent));
        assert!(robots.allows_for(allowed, agent));
        assert_eq!(robots.crawl_delay_for(agent), Some(delay));
    }
    assert!(
        robots
            .with_partial_matches()
            .allows_for("/two/page", "Bot.One")
    );
}

#[test]
fn repeated_groups_merge_rules_for_shared_agents_and_the_wildcard() {
    let robots = RobotsTxt::new(
        "User-agent: MyBot\nUser-agent: OtherBot\nDisallow: /private/\nAllow: /private/shared/\n\n\
         User-agent: *\nDisallow: /global/\nAllow: /global/public/\n\n\
         User-agent: MYBOT/1.0\nAllow: /private/public/\nDisallow: /extra/\n\n\
         User-agent: *\nDisallow: /other/\n",
    );
    assert!(!robots.allows_for("/private/page", "MyBot"));
    assert!(!robots.allows_for("/extra/page", "MyBot"));
    assert!(robots.allows_for("/private/shared/page", "MyBot"));
    assert!(robots.allows_for("/private/public/page", "MyBot"));
    assert!(!robots.allows_for("/private/public/page", "OtherBot"));
    assert!(!robots.allows_for("/global/page", "UnknownBot"));
    assert!(!robots.allows_for("/other/page", "UnknownBot"));
    assert!(robots.allows_for("/global/public/page", "UnknownBot"));
    assert!(robots.allows_for("/global/page", "MyBot"));
}

#[test]
fn trailing_comments_are_removed_from_agents_rules_and_delays() {
    let robots = RobotsTxt::new(
        "# full-line comment\nUser-agent: foobot # crawler\nDisallow: /private # keep out\n\
         Allow: /private/public#ok\nCrawl-delay: 2.5 # seconds\n",
    );
    assert!(!robots.allows_for("/private", "foobot"));
    assert!(robots.allows_for("/private/public", "foobot"));
    assert!(robots.allows_for("/other", "foobot"));
    assert_eq!(robots.crawl_delay_for("foobot"), Some("2.5"));
    assert_eq!(
        robots.why_disallows("/private/page", "foobot").unwrap()[0].base_path,
        "/private"
    );
}

#[test]
fn trailing_comments_preserve_percent_encoded_hashes() {
    let robots = RobotsTxt::new(
        "User-agent: *\nDisallow: /private%23part#comment\nAllow: /private%23part/public#comment\n",
    );
    assert!(!robots.allows("/private%23part"));
    assert!(robots.allows("/private"));
    assert!(robots.allows("/private%23part/public"));
}

#[test]
fn tabs_after_colons_are_trimmed_from_directive_values() {
    let robots = RobotsTxt::new(
        "User-agent:\t foobot\t\nDisallow: \t/private\t\nAllow:\t/private/public\t\nCrawl-delay:\t5\t\n",
    );
    assert!(!robots.allows_for("/private", "foobot"));
    assert!(robots.allows_for("/private/public", "foobot"));
    assert!(robots.allows_for("/other", "foobot"));
    assert_eq!(robots.crawl_delay_for("foobot"), Some("5"));
}

#[test]
fn bare_cr_and_mixed_line_endings_separate_directives() {
    for content in [
        "User-agent: foobot\rDisallow: /private\rAllow: /private/public\rCrawl-delay: 3\rUser-agent: barbot\rDisallow: /\rCrawl-delay: 7",
        "User-agent: foobot\rDisallow: /private\r\nAllow: /private/public\nCrawl-delay: 3\rUser-agent: barbot\nDisallow: /\r\nCrawl-delay: 7",
    ] {
        let robots = RobotsTxt::new(content);
        assert!(!robots.allows_for("/private", "foobot"));
        assert!(robots.allows_for("/private/public", "foobot"));
        assert!(robots.allows_for("/other", "foobot"));
        assert!(!robots.allows_for("/other", "barbot"));
        assert_eq!(robots.crawl_delay_for("foobot"), Some("3"));
        assert_eq!(robots.crawl_delay_for("barbot"), Some("7"));
    }
}
