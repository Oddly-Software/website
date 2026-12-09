//! The dev log's Atom feed (RFC 4287).

use crate::devlog::Post;

/// Escapes text for XML element content and attribute values.
pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

fn timestamp(post: &Post) -> String {
    format!("{}T00:00:00Z", post.date_iso())
}

/// Builds the feed for `posts`, newest first. `site_url` is the public origin, such as
/// `https://oddly.oddsoul.net`; relative links in post bodies resolve against it through
/// `xml:base`.
pub fn atom(site_url: &str, posts: &[&Post]) -> String {
    let site = escape_xml(site_url);
    let updated = posts
        .iter()
        .max_by_key(|p| p.date)
        .map_or_else(|| "1970-01-01T00:00:00Z".to_owned(), |p| timestamp(p));
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    out.push_str(&format!(
        "<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:base=\"{site}/\" xml:lang=\"en-AU\">\n"
    ));
    out.push_str("  <title>Oddly Software dev log</title>\n");
    out.push_str("  <subtitle>News from Oddly Software: Oddly llama and Nup.</subtitle>\n");
    out.push_str(&format!("  <id>{site}/devlog</id>\n"));
    out.push_str(&format!(
        "  <link rel=\"self\" type=\"application/atom+xml\" href=\"{site}/devlog/feed.xml\"/>\n"
    ));
    out.push_str(&format!(
        "  <link rel=\"alternate\" type=\"text/html\" href=\"{site}/devlog\"/>\n"
    ));
    out.push_str(&format!("  <updated>{updated}</updated>\n"));
    out.push_str("  <author><name>Oddly Software</name></author>\n");
    out.push_str(&format!("  <icon>{site}/icon-192.png</icon>\n"));
    for post in posts {
        let url = format!("{site}{}", escape_xml(&post.url()));
        let time = timestamp(post);
        out.push_str("  <entry>\n");
        out.push_str(&format!("    <title>{}</title>\n", escape_xml(&post.title)));
        out.push_str(&format!(
            "    <link rel=\"alternate\" type=\"text/html\" href=\"{url}\"/>\n"
        ));
        out.push_str(&format!("    <id>{url}</id>\n"));
        out.push_str(&format!("    <published>{time}</published>\n"));
        out.push_str(&format!("    <updated>{time}</updated>\n"));
        for tag in &post.tags {
            out.push_str(&format!("    <category term=\"{}\"/>\n", escape_xml(tag)));
        }
        out.push_str(&format!(
            "    <summary>{}</summary>\n",
            escape_xml(&post.summary)
        ));
        let mut content = String::new();
        if let Some(cover) = &post.cover {
            content.push_str(&format!(
                "<p><img src=\"{}\" alt=\"{}\"></p>\n",
                escape_xml(&cover.url()),
                escape_xml(&cover.alt)
            ));
        }
        content.push_str(&post.html);
        out.push_str(&format!(
            "    <content type=\"html\">{}</content>\n",
            escape_xml(&content)
        ));
        out.push_str("  </entry>\n");
    }
    out.push_str("</feed>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devlog::{Known, parse_post};

    const KNOWN: Known<'static> = Known {
        projects: &[],
        media: &["kart.png"],
    };

    #[test]
    fn escapes() {
        assert_eq!(escape_xml("a<b>&\"c'"), "a&lt;b&gt;&amp;&quot;c&apos;");
    }

    #[test]
    fn empty_feed_is_valid() {
        let xml = atom("https://example.org", &[]);
        assert!(xml.contains("<updated>1970-01-01T00:00:00Z</updated>"));
        assert!(xml.ends_with("</feed>\n"));
        assert!(!xml.contains("<entry>"));
    }

    #[test]
    fn entries_carry_escaped_content() {
        let a = parse_post(
            "2026-11-12-a.md",
            "+++\ntitle = \"Karts & <parts>\"\ntags = [\"nup\"]\ncover = \"kart.png\"\ncover_alt = \"A \\\"kart\\\"\"\n+++\nHello **there**.\n",
            KNOWN,
        )
        .unwrap();
        let b = parse_post("2026-10-01-b.md", "+++\ntitle = \"B\"\n+++\nOld.\n", KNOWN).unwrap();
        let xml = atom("https://example.org", &[&a, &b]);
        assert!(xml.contains("xml:base=\"https://example.org/\""));
        assert!(
            xml.contains("<updated>2026-11-12T00:00:00Z</updated>\n  <author>"),
            "{xml}"
        );
        assert!(
            xml.contains("<title>Karts &amp; &lt;parts&gt;</title>"),
            "{xml}"
        );
        assert!(xml.contains("<id>https://example.org/devlog/a</id>"));
        assert!(xml.contains("<category term=\"nup\"/>"));
        assert!(xml.contains("&lt;strong&gt;there&lt;/strong&gt;"), "{xml}");
        assert!(
            xml.contains("src=&quot;/devlog/media/kart.png&quot;"),
            "{xml}"
        );
        assert!(
            xml.contains("alt=&quot;A &amp;quot;kart&amp;quot;&quot;"),
            "{xml}"
        );
        assert_eq!(xml.matches("<entry>").count(), 2);
        assert!(!xml.contains("<script"));
    }
}
