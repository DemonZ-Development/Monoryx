use egui::{RichText, Stroke};

#[derive(Debug, Clone, PartialEq)]
pub enum Span {
    Text(String, bool, bool, bool),
    Link(String, String),
    Image(String, String),
}

#[derive(Debug, Clone)]
pub enum Block {
    Paragraph(Vec<Span>),
    Heading(u8, Vec<Span>),
    List(Vec<(usize, Vec<Span>)>),
    Quote(Vec<Span>),
    Code(String),
    Rule,
    Table(Vec<Vec<Vec<Span>>>),
}

const INLINE_SCAN_ALLOWANCE: usize = 512 * 1024;
const INLINE_SCAN_WINDOW: usize = 4096;
const MAX_INPUT_BYTES: usize = 1024 * 1024;
const MAX_BLOCKS: usize = 2000;
const MAX_TABLE_ROWS: usize = 200;
const MAX_TABLE_COLS: usize = 24;
const MAX_LIST_ITEMS: usize = 1000;
const MAX_CODE_BYTES: usize = 64 * 1024;
const MAX_REFS: usize = 512;
const TRUNCATION_NOTE: &str = "\n... description truncated";

pub fn parse(markdown: &str) -> Vec<Block> {
    let markdown = markdown.get(..MAX_INPUT_BYTES).unwrap_or(markdown);
    let mut refs = std::collections::HashMap::new();
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if let Some(bracket_end) = trimmed.find("]:") {
                let key = trimmed[1..bracket_end].trim().to_ascii_lowercase();
                let url = trimmed[bracket_end + 2..].trim();
                let clean_url = url.split_whitespace().next().unwrap_or(url);
                if !key.is_empty()
                    && refs.len() < MAX_REFS
                    && (clean_url.starts_with("http://") || clean_url.starts_with("https://"))
                {
                    refs.insert(key, clean_url.to_string());
                }
            }
        }
    }

    let lines: Vec<&str> = markdown.lines().collect();
    let mut blocks = Vec::new();
    let mut index = 0;
    while index < lines.len() && blocks.len() < MAX_BLOCKS {
        let line = lines[index].trim();
        if line.is_empty() || is_reference_line(line) || is_ignorable_html_line(line) {
            index += 1;
            continue;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            let fence = &line[..3];
            index += 1;
            let mut code = String::new();
            let mut truncated = false;
            while index < lines.len() && !lines[index].trim().starts_with(fence) {
                if code.len() >= MAX_CODE_BYTES {
                    truncated = true;
                    index += 1;
                    continue;
                }
                if !code.is_empty() {
                    code.push('\n');
                }
                let remaining = MAX_CODE_BYTES.saturating_sub(code.len());
                if lines[index].len() > remaining {
                    if let Some(head) = lines[index].get(..remaining) {
                        code.push_str(head);
                    }
                    truncated = true;
                    index += 1;
                    continue;
                }
                code.push_str(lines[index]);
                index += 1;
            }
            if truncated {
                code.push_str(TRUNCATION_NOTE);
            }
            blocks.push(Block::Code(code));
            index += 1;
            continue;
        }
        let level = line.bytes().take_while(|byte| *byte == b'#').count();
        if (1..=6).contains(&level) && line.as_bytes().get(level) == Some(&b' ') {
            blocks.push(Block::Heading(
                level as u8,
                parse_inline_with_refs(line[level..].trim(), &refs),
            ));
            index += 1;
            continue;
        }
        if let Some(h) = parse_html_heading(line, &refs) {
            blocks.push(h);
            index += 1;
            continue;
        }
        if matches!(line, "---" | "***" | "___") || is_html_rule(line) {
            blocks.push(Block::Rule);
            index += 1;
            continue;
        }
        if line.starts_with('>') {
            let mut quote = String::new();
            while index < lines.len() && lines[index].trim().starts_with('>') {
                if !quote.is_empty() {
                    quote.push(' ');
                }
                quote.push_str(lines[index].trim().trim_start_matches('>').trim());
                index += 1;
            }
            blocks.push(Block::Quote(parse_inline_with_refs(&quote, &refs)));
            continue;
        }
        if is_table_line(line) && index + 1 < lines.len() && is_table_separator(lines[index + 1]) {
            let mut rows = vec![parse_table_row(line, &refs)];
            index += 2;
            while index < lines.len()
                && rows.len() < MAX_TABLE_ROWS
                && is_table_line(lines[index].trim())
            {
                rows.push(parse_table_row(lines[index], &refs));
                index += 1;
            }
            while index < lines.len() && is_table_line(lines[index].trim()) {
                index += 1;
            }
            for row in &mut rows {
                row.truncate(MAX_TABLE_COLS);
            }
            blocks.push(Block::Table(rows));
            continue;
        }
        if let Some((indent, item)) = list_item(lines[index]) {
            let mut items = vec![(indent, parse_inline_with_refs(item, &refs))];
            index += 1;
            while index < lines.len() && items.len() < MAX_LIST_ITEMS {
                if let Some((indent, item)) = list_item(lines[index]) {
                    items.push((indent, parse_inline_with_refs(item, &refs)));
                    index += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block::List(items));
            continue;
        }
        if is_image_line(line) {
            blocks.push(Block::Paragraph(parse_inline_with_refs(line, &refs)));
            index += 1;
            continue;
        }
        let mut paragraph = line.to_owned();
        index += 1;
        while index < lines.len() {
            let next = lines[index].trim();
            if next.is_empty()
                || is_reference_line(next)
                || is_ignorable_html_line(next)
                || is_image_line(next)
                || parse_html_heading(next, &refs).is_some()
                || is_html_rule(next)
                || matches!(next, "---" | "***" | "___")
                || next.starts_with('#')
                || next.starts_with('>')
                || next.starts_with("```")
                || next.starts_with("~~~")
                || list_item(lines[index]).is_some()
                || (is_table_line(next)
                    && index + 1 < lines.len()
                    && is_table_separator(lines[index + 1]))
            {
                break;
            }
            paragraph.push(' ');
            paragraph.push_str(next);
            index += 1;
        }
        blocks.push(Block::Paragraph(parse_inline_with_refs(&paragraph, &refs)));
    }
    blocks
}

fn is_reference_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with('[') {
        if let Some(bracket_end) = trimmed.find("]:") {
            let url = trimmed[bracket_end + 2..].trim();
            let clean_url = url.split_whitespace().next().unwrap_or(url);
            return clean_url.starts_with("http://") || clean_url.starts_with("https://");
        }
    }
    false
}

fn decode_inline_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let mut no_gt = false;
    let mut no_semicolon = false;
    while !rest.is_empty() {
        let Some(offset) = rest.find(['<', '&']) else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..offset]);
        rest = &rest[offset..];
        if rest.is_empty() {
            break;
        }
        if rest.starts_with('&') {
            if no_semicolon {
                out.push('&');
                rest = &rest[1..];
                continue;
            }
            match entity_len(rest) {
                Some(len) => {
                    out.push_str(&decode_entity(&rest[..len]));
                    rest = &rest[len..];
                }
                None => {
                    if !rest[1..].contains(';') {
                        no_semicolon = true;
                    }
                    out.push('&');
                    rest = &rest[1..];
                }
            }
            continue;
        }
        if no_gt {
            out.push('<');
            rest = &rest[1..];
            continue;
        }
        match rest.find('>') {
            Some(end) => {
                if is_break_tag(&rest[1..end]) {
                    out.push('\n');
                }
                rest = &rest[end + 1..];
            }
            None => {
                no_gt = true;
                out.push('<');
                rest = &rest[1..];
            }
        }
    }
    out
}

fn is_break_tag(tag: &str) -> bool {
    let name = tag
        .trim_start_matches('/')
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(name.as_str(), "br" | "wbr")
}

fn entity_len(s: &str) -> Option<usize> {
    let end = s[1..].find(';')? + 1;
    let body = &s[1..end];
    if !body.is_empty()
        && body
            .strip_prefix('#')
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_alphanumeric()))
    {
        return Some(end + 1);
    }
    match body.to_ascii_lowercase().as_str() {
        "nbsp" | "amp" | "lt" | "gt" | "quot" | "apos" | "copy" | "reg" | "trade" | "ndash"
        | "mdash" | "hellip" | "laquo" | "raquo" | "middot" | "bull" | "deg" => Some(end + 1),
        _ => None,
    }
}

fn decode_entity(entity: &str) -> String {
    let body = &entity[1..entity.len() - 1];
    let decoded = match body.to_ascii_lowercase().as_str() {
        "nbsp" => Some(' '),
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "ndash" | "mdash" => Some('-'),
        "hellip" => Some('\u{2026}'),
        "laquo" => Some('\u{ab}'),
        "raquo" => Some('\u{bb}'),
        "middot" | "bull" => Some('\u{b7}'),
        "deg" => Some('\u{b0}'),
        "copy" => Some('\u{a9}'),
        "reg" => Some('\u{ae}'),
        "trade" => Some('\u{2122}'),
        other => other.strip_prefix('#').and_then(decode_numeric),
    };
    decoded.map(String::from).unwrap_or_default()
}

fn decode_numeric(body: &str) -> Option<char> {
    let (radix, digits) = if let Some(hex) = body.strip_prefix(['x', 'X']) {
        (16, hex)
    } else {
        (10, body)
    };
    if digits.is_empty() {
        return None;
    }
    let code = u32::from_str_radix(digits, radix).ok()?;
    char::from_u32(code)
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    let mut in_quote = None;
    for ch in s.chars() {
        if in_tag {
            if let Some(q) = in_quote {
                if ch == q {
                    in_quote = None;
                }
            } else if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
            } else if ch == '>' {
                in_tag = false;
            }
        } else if ch == '<' {
            in_tag = true;
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_ignorable_html_line(line: &str) -> bool {
    let t = line.trim();
    if !t.starts_with('<') || !t.ends_with('>') {
        return false;
    }
    let stripped = strip_html_tags(t);
    if !stripped.trim().is_empty() {
        return false;
    }
    let inner = t[1..t.len() - 1].trim();
    let name = inner
        .trim_start_matches('/')
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        name.as_str(),
        "center"
            | "details"
            | "summary"
            | "div"
            | "p"
            | "span"
            | "font"
            | "section"
            | "header"
            | "footer"
            | "article"
            | "table"
            | "tbody"
            | "thead"
            | "tr"
            | "td"
            | "th"
            | "br"
            | "hr"
    )
}

fn is_html_rule(line: &str) -> bool {
    let t = line.trim();
    t.eq_ignore_ascii_case("<hr>")
        || t.eq_ignore_ascii_case("<hr/>")
        || t.eq_ignore_ascii_case("<hr />")
}

fn parse_html_heading(
    line: &str,
    refs: &std::collections::HashMap<String, String>,
) -> Option<Block> {
    let t = line.trim();
    if !(t.starts_with("<h") || t.starts_with("<H")) {
        return None;
    }
    let bytes = t.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    let level_char = bytes[2];
    if !(b'1'..=b'6').contains(&level_char) {
        return None;
    }
    let level = level_char - b'0';
    let gt = t.find('>')?;
    let close_tag = format!("</h{}>", level as char);
    let close_tag_upper = format!("</H{}>", level as char);
    let inner = if let Some(close_pos) = t.find(&close_tag).or_else(|| t.find(&close_tag_upper)) {
        &t[gt + 1..close_pos]
    } else {
        &t[gt + 1..]
    };
    let clean = strip_html_tags(inner);
    Some(Block::Heading(
        level,
        parse_inline_with_refs(clean.trim(), refs),
    ))
}

fn is_image_line(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("![")
        || t.starts_with("<img")
        || t.starts_with("<IMG")
        || (t.starts_with('[') && (t.contains("<img") || t.contains("<IMG")))
        || ((t.starts_with("<a ") || t.starts_with("<A "))
            && (t.contains("<img") || t.contains("<IMG")))
}

fn list_item(line: &str) -> Option<(usize, &str)> {
    let indent = line.len() - line.trim_start().len();
    let text = line.trim_start();
    for marker in ["- ", "* ", "+ "] {
        if let Some(item) = text.strip_prefix(marker) {
            return Some((indent, item));
        }
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0
        && text.as_bytes().get(digits) == Some(&b'.')
        && text.as_bytes().get(digits + 1) == Some(&b' ')
    {
        return Some((indent, &text[digits + 2..]));
    }
    None
}

fn is_table_line(line: &str) -> bool {
    line.contains('|')
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim().trim_matches('|').trim();
    trimmed.contains('-')
        && trimmed
            .chars()
            .all(|ch| matches!(ch, '-' | ':' | '|' | ' '))
}

fn parse_table_row(line: &str, refs: &std::collections::HashMap<String, String>) -> Vec<Vec<Span>> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| parse_inline_with_refs(cell.trim(), refs))
        .collect()
}

fn extract_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    for quote in ["\"", "'"] {
        let pattern = format!("{name}={quote}");
        if let Some(pos) = tag.find(&pattern) {
            let start = pos + pattern.len();
            if let Some(len) = tag[start..].find(quote) {
                return Some(&tag[start..start + len]);
            }
        }
    }
    None
}

fn label_from_badge_or_url(img_src: &str, target_url: &str) -> Option<String> {
    for query_key in ["label=", "logo=", "message="] {
        if let Some(pos) = img_src.find(query_key) {
            let val = &img_src[pos + query_key.len()..];
            let end = val.find('&').unwrap_or(val.len());
            let raw = &val[..end];
            let clean = raw.replace(['_', '-'], " ");
            if !clean.trim().is_empty() {
                return Some(clean.trim().to_string());
            }
        }
    }
    let lower_src = img_src.to_ascii_lowercase();
    let lower_target = target_url.to_ascii_lowercase();
    if lower_src.contains("discord") || lower_target.contains("discord") {
        return Some("Discord".to_string());
    }
    if lower_src.contains("kofi") || lower_src.contains("ko-fi") || lower_target.contains("ko-fi") {
        return Some("Ko-fi".to_string());
    }
    if lower_src.contains("patreon") || lower_target.contains("patreon") {
        return Some("Patreon".to_string());
    }
    if lower_src.contains("license") || lower_target.contains("license") {
        return Some("License".to_string());
    }
    if lower_target.contains("curseforge.com") {
        return Some("CurseForge".to_string());
    }
    if lower_target.contains("modrinth.com") {
        return Some("Modrinth".to_string());
    }
    if lower_target.contains("bisecthosting.com") {
        return Some("BisectHosting".to_string());
    }
    if lower_target.contains("github.com") {
        if lower_target.contains("/issues") {
            return Some("Issues".to_string());
        }
        if lower_target.contains("/wiki") {
            return Some("Wiki".to_string());
        }
        return Some("GitHub".to_string());
    }
    None
}

fn strip_emphasis_markers(text: &str) -> String {
    text.replace("**", "").replace("__", "")
}

fn extract_link_label(inner: &str, target_url: &str) -> String {
    let trimmed = inner.trim();
    if let Some(start) = trimmed.find("<img") {
        if let Some(end) = trimmed[start..].find('>') {
            let tag = &trimmed[start..start + end + 1];
            if let Some(alt) = extract_attr(tag, "alt") {
                if !alt.trim().is_empty() {
                    return decode_inline_text(alt.trim());
                }
            }
            if let Some(title) = extract_attr(tag, "title") {
                if !title.trim().is_empty() {
                    return decode_inline_text(title.trim());
                }
            }
            let before = &trimmed[..start];
            let after = &trimmed[start + end + 1..];
            let surrounding = format!("{} {}", before.trim(), after.trim());
            let clean = strip_html_tags(&surrounding);
            let decoded = decode_inline_text(&clean);
            if !decoded.trim().is_empty() {
                return decoded.trim().to_string();
            }
            if let Some(src) = extract_attr(tag, "src") {
                if let Some(label) = label_from_badge_or_url(src, target_url) {
                    return label;
                }
            }
        }
    }
    if let Some(after) = trimmed.strip_prefix("![") {
        if let Some(close) = after.find(']') {
            let alt = &after[..close];
            if !alt.trim().is_empty() {
                return decode_inline_text(alt.trim());
            }
        }
    }
    let stripped = strip_html_tags(trimmed);
    let decoded = decode_inline_text(&stripped);
    let clean = strip_emphasis_markers(decoded.trim());
    if !clean.trim().is_empty() {
        return clean.trim().to_string();
    }
    if let Some(label) = label_from_badge_or_url("", target_url) {
        return label;
    }
    if let Ok(parsed) = url::Url::parse(target_url) {
        if let Some(host) = parsed.host_str() {
            let host_clean = host.strip_prefix("www.").unwrap_or(host);
            return host_clean.to_string();
        }
    }
    "Link".to_string()
}

fn find_matching_close(s: &str, open: char, close: char, budget: &mut usize) -> Option<usize> {
    let limit = INLINE_SCAN_WINDOW.min(s.len());
    let window = s.get(..limit)?;
    let mut depth = 0u32;
    let mut scanned = 0usize;
    for (idx, ch) in window.char_indices() {
        scanned += ch.len_utf8();
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                *budget = budget.saturating_sub(scanned);
                return Some(idx);
            }
        }
    }
    *budget = budget.saturating_sub(scanned);
    None
}

fn find_within(s: &str, needle: &str, budget: &mut usize) -> Option<usize> {
    let limit = INLINE_SCAN_WINDOW.min(s.len());
    let window = s.get(..limit)?;
    let found = window.find(needle);
    *budget = budget.saturating_sub(found.map_or(window.len(), |at| at + needle.len()));
    found
}

#[cfg(test)]
pub fn parse_inline(input: &str) -> Vec<Span> {
    let refs = std::collections::HashMap::new();
    parse_inline_with_refs(input, &refs)
}

fn parse_inline_with_refs(
    input: &str,
    refs: &std::collections::HashMap<String, String>,
) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut rest = input;
    let mut budget = INLINE_SCAN_ALLOWANCE;
    while !rest.is_empty() {
        if budget == 0 {
            spans.push(Span::Text(decode_inline_text(rest), false, false, false));
            break;
        }

        if rest.starts_with('\\') && rest.len() > 1 {
            let next_byte = rest.as_bytes()[1];
            if matches!(next_byte, b'<' | b'[' | b'!' | b'*' | b'_' | b'`' | b'#') {
                rest = &rest[1..];
            }
        }
        if rest.starts_with("<img") || rest.starts_with("<IMG") {
            if let Some(gt) = find_within(rest, ">", &mut budget) {
                let tag = &rest[..gt + 1];
                if let Some(src) = extract_attr(tag, "src") {
                    let raw_alt = extract_attr(tag, "alt")
                        .or_else(|| extract_attr(tag, "title"))
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("image"));
                    let alt_label = if let Some(a) = raw_alt {
                        decode_inline_text(a)
                    } else if let Some(badge) = label_from_badge_or_url(src, "") {
                        badge
                    } else {
                        "Image".to_string()
                    };
                    spans.push(Span::Image(alt_label, src.trim().to_string()));
                    rest = &rest[gt + 1..];
                    continue;
                }
            }
        }
        if rest.starts_with("<a ") || rest.starts_with("<A ") {
            if let Some(gt) = find_within(rest, ">", &mut budget) {
                let tag = &rest[..gt + 1];
                if let Some(href) = extract_attr(tag, "href") {
                    let close_opt = find_within(&rest[gt + 1..], "</a>", &mut budget)
                        .or_else(|| find_within(&rest[gt + 1..], "</A>", &mut budget));
                    if let Some(close_a) = close_opt {
                        let inner = &rest[gt + 1..gt + 1 + close_a];
                        let label = extract_link_label(inner, href.trim());
                        spans.push(Span::Link(label, href.trim().to_string()));
                        rest = &rest[gt + 1 + close_a + 4..];
                        continue;
                    }
                }
            }
        }
        if rest.starts_with("<summary>") || rest.starts_with("<SUMMARY>") {
            if let Some(close) = find_within(rest, "</summary>", &mut budget)
                .or_else(|| find_within(rest, "</SUMMARY>", &mut budget))
            {
                let title = &rest[9..close];
                spans.push(Span::Text(
                    decode_inline_text(title.trim()),
                    true,
                    false,
                    false,
                ));
                rest = &rest[close + 10..];
                continue;
            }
        }
        if rest.starts_with('<') {
            if let Some(gt) = find_within(rest, ">", &mut budget) {
                let tag_body = rest[1..gt].trim();
                if tag_body.eq_ignore_ascii_case("br")
                    || tag_body.eq_ignore_ascii_case("br/")
                    || tag_body.eq_ignore_ascii_case("br /")
                {
                    spans.push(Span::Text("\n".to_string(), false, false, false));
                }
                rest = &rest[gt + 1..];
                continue;
            }
        }
        if rest.starts_with("![") {
            let after_bang = &rest[1..];
            if let Some(close) = find_matching_close(after_bang, '[', ']', &mut budget) {
                let alt = &after_bang[1..close];
                if after_bang[close..].starts_with("](") {
                    let url_start = close + 2;
                    if let Some(paren_close) =
                        find_within(&after_bang[url_start..], ")", &mut budget)
                    {
                        let url = &after_bang[url_start..url_start + paren_close];
                        let clean_alt = decode_inline_text(alt.trim());
                        spans.push(Span::Image(clean_alt, url.trim().to_string()));
                        rest = &after_bang[url_start + paren_close + 1..];
                        continue;
                    }
                }
            }
        }
        if rest.starts_with('[') {
            if let Some(close) = find_matching_close(rest, '[', ']', &mut budget) {
                let inner = &rest[1..close];
                if rest[close..].starts_with("](") {
                    let url_start = close + 2;
                    if let Some(paren_close) = find_within(&rest[url_start..], ")", &mut budget) {
                        let url = &rest[url_start..url_start + paren_close];
                        let label = extract_link_label(inner, url.trim());
                        spans.push(Span::Link(label, url.trim().to_string()));
                        rest = &rest[url_start + paren_close + 1..];
                        continue;
                    }
                } else if rest[close..].starts_with("][") {
                    let ref_start = close + 2;
                    if let Some(ref_close) = find_within(&rest[ref_start..], "]", &mut budget) {
                        let ref_key = rest[ref_start..ref_start + ref_close]
                            .trim()
                            .to_ascii_lowercase();
                        if let Some(url) = refs.get(&ref_key) {
                            let label = extract_link_label(inner, url);
                            spans.push(Span::Link(label, url.clone()));
                            rest = &rest[ref_start + ref_close + 1..];
                            continue;
                        }
                    }
                } else {
                    let key = inner.trim().to_ascii_lowercase();
                    if let Some(url) = refs.get(&key) {
                        let label = extract_link_label(inner, url);
                        spans.push(Span::Link(label, url.clone()));
                        rest = &rest[close + 1..];
                        continue;
                    }
                }
            }
        }
        let mut matched = false;
        for (marker, bold, italic, code) in [
            ("**", true, false, false),
            ("__", true, false, false),
            ("*", false, true, false),
            ("_", false, true, false),
            ("`", false, false, true),
        ] {
            if let Some(after) = rest.strip_prefix(marker) {
                if let Some(end) = find_within(after, marker, &mut budget) {
                    if end > 0 {
                        let text = if code {
                            after[..end].to_owned()
                        } else {
                            decode_inline_text(&after[..end])
                        };
                        spans.push(Span::Text(text, bold, italic, code));
                        rest = &after[end + marker.len()..];
                        matched = true;
                        break;
                    }
                }
            }
        }
        if matched {
            continue;
        }
        let next = rest
            .char_indices()
            .skip(1)
            .take_while(|(i, _)| *i <= INLINE_SCAN_WINDOW)
            .find(|(_, ch)| matches!(ch, '<' | '!' | '[' | '*' | '_' | '`' | '\\'))
            .map(|(i, _)| i)
            .unwrap_or_else(|| rest.len().min(INLINE_SCAN_WINDOW).clamp(1, rest.len()));
        budget = budget.saturating_sub(next);
        let text = decode_inline_text(&rest[..next]);
        spans.push(Span::Text(text, false, false, false));
        rest = &rest[next..];
    }
    spans
}

pub fn show(ui: &mut egui::Ui, blocks: &[Block]) -> Option<String> {
    show_inner(ui, blocks, None)
}

pub fn show_project(
    ui: &mut egui::Ui,
    blocks: &[Block],
    state: &mut crate::app::state::AppState,
) -> Option<String> {
    show_inner(ui, blocks, Some(state))
}

fn show_inner(
    ui: &mut egui::Ui,
    blocks: &[Block],
    mut state: Option<&mut crate::app::state::AppState>,
) -> Option<String> {
    let p = crate::ui::theme::palette(ui.ctx());
    let mut selected_image = None;
    for block in blocks {
        match block {
            Block::Paragraph(spans) => draw_inline(
                ui,
                spans,
                12.5,
                false,
                &mut selected_image,
                state.as_deref_mut(),
            ),
            Block::Heading(level, spans) => {
                let size = match level {
                    1 => 21.0,
                    2 => 18.0,
                    3 => 15.5,
                    _ => 13.5,
                };
                ui.add_space(if *level <= 2 { 10.0 } else { 5.0 });
                draw_inline(
                    ui,
                    spans,
                    size,
                    true,
                    &mut selected_image,
                    state.as_deref_mut(),
                );
            }
            Block::List(items) => {
                for (indent, spans) in items {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space((*indent as f32).min(36.0));
                        ui.label(RichText::new("•").color(p.text2));
                        draw_spans(
                            ui,
                            spans,
                            12.5,
                            false,
                            &mut selected_image,
                            state.as_deref_mut(),
                        );
                    });
                }
            }
            Block::Quote(spans) => {
                egui::Frame::new()
                    .fill(p.elevated2)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(egui::CornerRadius::same(crate::ui::theme::control_radius(
                        ui.ctx(),
                    )))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        draw_inline(
                            ui,
                            spans,
                            12.5,
                            false,
                            &mut selected_image,
                            state.as_deref_mut(),
                        );
                    });
            }
            Block::Code(code) => {
                egui::Frame::new()
                    .fill(p.elevated2)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(egui::CornerRadius::same(crate::ui::theme::control_radius(
                        ui.ctx(),
                    )))
                    .inner_margin(egui::Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(code).monospace().size(12.0).color(p.text2),
                            )
                            .selectable(true)
                            .wrap(),
                        );
                    });
            }
            Block::Rule => {
                ui.separator();
            }
            Block::Table(rows) => {
                egui::Grid::new(ui.next_auto_id())
                    .striped(true)
                    .min_col_width(90.0)
                    .show(ui, |ui| {
                        for (row_index, row) in rows.iter().enumerate() {
                            for cell in row {
                                draw_inline(
                                    ui,
                                    cell,
                                    12.0,
                                    row_index == 0,
                                    &mut selected_image,
                                    state.as_deref_mut(),
                                );
                            }
                            ui.end_row();
                        }
                    });
            }
        }
        ui.add_space(5.0);
    }
    selected_image
}

fn draw_inline(
    ui: &mut egui::Ui,
    spans: &[Span],
    size: f32,
    strong: bool,
    selected_image: &mut Option<String>,
    state: Option<&mut crate::app::state::AppState>,
) {
    ui.horizontal_wrapped(|ui| draw_spans(ui, spans, size, strong, selected_image, state));
}

fn draw_spans(
    ui: &mut egui::Ui,
    spans: &[Span],
    size: f32,
    strong: bool,
    selected_image: &mut Option<String>,
    mut state: Option<&mut crate::app::state::AppState>,
) {
    let p = crate::ui::theme::palette(ui.ctx());
    for span in spans {
        match span {
            Span::Text(value, bold, italic, code) => {
                let mut text = RichText::new(value).size(size).color(if strong || *bold {
                    p.text
                } else {
                    p.text2
                });
                if strong || *bold {
                    text = text.strong();
                }
                if *italic {
                    text = text.italics();
                }
                if *code {
                    text = text.monospace().background_color(p.elevated2);
                }
                ui.add(egui::Label::new(text).selectable(true));
            }
            Span::Link(label, url) => {
                if url.starts_with("https://") || url.starts_with("http://") {
                    ui.hyperlink_to(label, url);
                } else {
                    ui.label(RichText::new(label).size(size).color(p.muted));
                }
            }
            Span::Image(label, url) => {
                if !(url.starts_with("https://") || url.starts_with("http://")) {
                    continue;
                }
                let mut handled = false;
                if let Some(st) = state.as_deref_mut() {
                    handled = true;
                    st.ensure_thumb_sized(url, 720, 450);
                    if let Some(tex) = st.thumbnails.get(url) {
                        let tex_size = tex.size();
                        let tex_w = tex_size[0].max(1) as f32;
                        let tex_h = tex_size[1].max(1) as f32;
                        let max_w = ui.available_width().clamp(160.0, 560.0);
                        let scale = (max_w / tex_w).min(340.0 / tex_h).min(1.0);
                        let display_size =
                            egui::vec2((tex_w * scale).max(80.0), (tex_h * scale).max(45.0));
                        let resp = ui.add(
                            egui::Image::new((tex.id(), display_size))
                                .fit_to_exact_size(display_size)
                                .corner_radius(8)
                                .sense(egui::Sense::click()),
                        );
                        if resp.clicked() {
                            *selected_image = Some(url.clone());
                        }
                        resp.on_hover_text("Click to view full image");
                    } else if st.failed_thumbs.contains(url) {
                        if ui
                            .link("🖼 Image unavailable — open original")
                            .on_hover_text(url)
                            .clicked()
                        {
                            let _ = open::that(url);
                        }
                    } else {
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(240.0, 110.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, 8, p.elevated2);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Loading image…",
                            egui::FontId::proportional(12.0),
                            p.muted,
                        );
                        if resp.clicked() {
                            *selected_image = Some(url.clone());
                        }
                    }
                }
                if handled {
                    continue;
                }
                let clean = decode_inline_text(&strip_html_tags(label));
                let clean_label = clean.trim();
                let display = if clean_label.is_empty() || clean_label.eq_ignore_ascii_case("image")
                {
                    "🖼 Image".to_string()
                } else {
                    format!("🖼 {clean_label}")
                };
                if ui
                    .link(display)
                    .on_hover_text("Click to view full image")
                    .clicked()
                {
                    *selected_image = Some(url.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_project_sections_and_images() {
        let blocks = parse("# Title\n\nSome **bold** text and [site](https://example.com).\n\n- First\n- Second\n\n![Preview](https://example.com/image.png)");
        assert!(matches!(blocks[0], Block::Heading(1, _)));
        assert!(matches!(blocks[2], Block::List(_)));
        assert!(matches!(blocks[3], Block::Paragraph(_)));
        assert!(matches!(
            parse_inline("![Preview](https://example.com/image.png)")[0],
            Span::Image(_, _)
        ));
    }

    #[test]
    fn bold_markers_inside_link_labels_do_not_leak() {
        let spans = parse_inline("[**Complementary Installer**](https://example.com/get)");
        assert_eq!(spans.len(), 1);
        if let Span::Link(label, url) = &spans[0] {
            assert_eq!(label, "Complementary Installer");
            assert_eq!(url, "https://example.com/get");
        } else {
            panic!("expected link span, got {spans:?}");
        }
    }

    #[test]
    fn parses_html_and_reference_links() {
        let doc = "<center>\n[<img src=\"https://example.com/i.png\" alt=\"Logo\"/>](https://example.com)\n</center>\n\nSee [terms][1].\n\n[1]: https://example.com/terms";
        let blocks = parse(doc);
        assert!(!blocks.is_empty());
    }

    #[test]
    fn decodes_html_entities_and_strips_nested_tags() {
        let spans =
            parse_inline("[<span style=\"font-size:24px\">here</span>](https://example.com)");
        assert_eq!(spans.len(), 1);
        if let Span::Link(label, url) = &spans[0] {
            assert_eq!(label, "here");
            assert_eq!(url, "https://example.com");
        } else {
            panic!("expected link span");
        }

        let badge = parse_inline("[<img src=\"https://img.shields.io/discord/12345\" width=\"285\" height=\"40\">](https://discord.gg/test)");
        assert_eq!(badge.len(), 1);
        if let Span::Link(label, _) = &badge[0] {
            assert_eq!(label, "Discord");
        } else {
            panic!("expected link span");
        }

        let text = parse_inline("Installation&nbsp;&nbsp;and&nbsp;&ndash;&nbsp;Setup");
        assert_eq!(
            text[0],
            Span::Text("Installation  and - Setup".to_string(), false, false, false)
        );
    }

    #[test]
    fn parses_html_headings_and_image_blocks() {
        let doc = "<h2 align=\"center\">Installation</h2>\n![Banner](https://example.com/banner.png)\nSome description";
        let blocks = parse(doc);
        assert_eq!(blocks.len(), 3);
        assert!(matches!(blocks[0], Block::Heading(2, _)));
        assert!(matches!(blocks[1], Block::Paragraph(_)));
        assert!(matches!(blocks[2], Block::Paragraph(_)));
    }

    #[test]
    fn realistic_curseforge_html_never_leaks_raw_markup() {
        let mut body = String::new();
        for index in 0..400 {
            body.push_str("<span style=\"font-size:14px\">word");
            body.push_str(&index.to_string());
            body.push_str(" **bold** and [link](https://example.com/) plus </span> ");
        }
        assert!(body.len() > 20_000, "fixture must be realistically long");
        let blocks = parse(&body);
        let mut rendered = String::new();
        for block in &blocks {
            if let Block::Paragraph(spans) = block {
                for span in spans {
                    match span {
                        Span::Text(text, _, _, _) => rendered.push_str(text),
                        Span::Link(label, _) => rendered.push_str(label),
                        Span::Image(label, _) => rendered.push_str(label),
                    }
                }
            }
        }
        for leaked in ["<span", "</span>", "<a ", "</a>", "style="] {
            assert!(
                !rendered.contains(leaked),
                "raw markup {leaked:?} leaked into rendered text: {:?}",
                &rendered[..rendered.len().min(300)]
            );
        }
        if let Some(at) = rendered.find('*') {
            panic!(
                "literal emphasis leaked at {at}: {:?}",
                &rendered[at.saturating_sub(80)..(at + 80).min(rendered.len())]
            );
        }
        assert!(
            rendered.contains("word399"),
            "content must survive: {rendered:?}"
        );
    }

    #[test]
    fn pathological_inline_input_parses_in_bounded_time() {
        let started = std::time::Instant::now();
        for body in [
            "[".repeat(200_000),
            "![".repeat(100_000),
            "[![".repeat(70_000),
            "![img".repeat(50_000),
            "<img".repeat(50_000),
        ] {
            let spans = parse_inline(&body);
            assert!(!spans.is_empty());
            let blocks = parse(&format!("{body}\n"));
            assert!(blocks.len() <= MAX_BLOCKS);
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(8),
            "inline parsing of adversarial input took {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn large_documents_stay_inside_render_budgets() {
        let doc = format!(
            "{}\n|{}\n|{}\n{}\n{}\n```\n{}\n```\n",
            "paragraph line\n".repeat(20_000),
            "h|h|h|h|h|h|".repeat(60),
            "|a|b|\n".repeat(5_000),
            "item ".repeat(20_000),
            "- list tail",
            "x".repeat(2_000_000),
        );
        let blocks = parse(&doc);
        assert!(blocks.len() <= MAX_BLOCKS);
        for block in &blocks {
            match block {
                Block::Table(rows) => {
                    assert!(rows.len() <= MAX_TABLE_ROWS);
                    assert!(rows.iter().all(|row| row.len() <= MAX_TABLE_COLS));
                }
                Block::List(items) => assert!(items.len() <= MAX_LIST_ITEMS),
                Block::Code(code) => {
                    assert!(code.len() <= MAX_CODE_BYTES + TRUNCATION_NOTE.len());
                    assert!(code.ends_with(TRUNCATION_NOTE));
                }
                _ => {}
            }
        }
    }

    #[test]
    fn ordinary_descriptions_are_never_truncated() {
        let doc = "# Title\n\nSome **bold** text with a [link](https://example.com).\n\n- one\n- two\n- three\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```\nkey = value\n```\n";
        let blocks = parse(doc);
        assert_eq!(blocks.len(), 5);
        assert!(matches!(blocks[0], Block::Heading(1, _)));
        assert!(matches!(blocks[1], Block::Paragraph(_)));
        assert!(matches!(blocks[2], Block::List(_)));
        assert!(matches!(blocks[3], Block::Table(_)));
        assert!(matches!(blocks[4], Block::Code(ref code) if code == "key = value"));
    }
}
