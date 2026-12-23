//! Core text-fixing logic. No file or terminal access here, so it is easy to test.

/// Split text into paragraphs (groups of non-empty lines).
pub fn paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut all = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                all.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        all.push(current);
    }
    all
}

fn is_list_item(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("• ") {
        return true;
    }
    let rest = t.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < t.len() && (rest.starts_with(". ") || rest.starts_with(") "))
}

/// Join wrapped lines, repair split words and remove extra spaces.
pub fn fix_paragraph(lines: &[&str]) -> String {
    let mut out = String::new();
    for line in lines {
        let clean = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if out.is_empty() {
            out = clean;
        } else if is_list_item(line) {
            out.push('\n');
            out.push_str(&clean);
        } else if splits_word(&out, &clean) {
            out.pop(); // drop the hyphen
            out.push_str(&clean);
        } else {
            out.push(' ');
            out.push_str(&clean);
        }
    }
    out
}

/// True for "exam-" followed by "ple".
fn splits_word(before: &str, after: &str) -> bool {
    let mut end = before.chars().rev();
    end.next() == Some('-')
        && end.next().is_some_and(char::is_alphabetic)
        && after.chars().next().is_some_and(char::is_lowercase)
}

/// Replace curly quotes, long dashes and ligatures with plain characters.
pub fn to_ascii_punctuation(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '‘' | '’' => "'".to_string(),
            '“' | '”' => "\"".to_string(),
            '–' | '—' => "-".to_string(),
            '…' => "...".to_string(),
            'ﬁ' => "fi".to_string(),
            'ﬂ' => "fl".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_lines_and_words() {
        assert_eq!(fix_paragraph(&["This is an exam-", "ple  of   text", "here."]),
                   "This is an example of text here.");
    }

    #[test]
    fn keeps_lists() {
        assert_eq!(fix_paragraph(&["Items:", "- one", "2. two"]), "Items:\n- one\n2. two");
    }

    #[test]
    fn splits_paragraphs() {
        assert_eq!(paragraphs("a\nb\n\n\nc\n").len(), 2);
    }
}
