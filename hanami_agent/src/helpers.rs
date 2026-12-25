pub mod subagent_management;
pub mod subagent_type_management;
use inquire::{
    CustomUserError,
    autocompletion::{Autocomplete, Replacement},
};
use std::{fs, path::Path};

/// Suggests file paths when the current word starts with '@'.
#[derive(Clone, Default)]
pub struct MentionCompleter;

/// Returns (text before the '@', partial path after it) if the cursor is in a mention.
fn split_mention(input: &str) -> Option<(&str, &str)> {
    let start = input.rfind('@')?;
    let before = &input[..start];
    let partial = &input[start + 1..];

    // Only count '@' at the start of a word (so "me@mail.com" is ignored),
    // and stop once the user typed a space after the path.
    if !(before.is_empty() || before.ends_with(char::is_whitespace))
        || partial.contains(char::is_whitespace)
    {
        return None;
    }
    Some((before, partial))
}

impl Autocomplete for MentionCompleter {
    fn get_suggestions(&mut self, input: &str) -> Result<Vec<String>, CustomUserError> {
        let Some((_, partial)) = split_mention(input) else {
            return Ok(vec![]);
        };

        // "src/ma" -> look in "src/" for names starting with "ma".
        let (dir, prefix) = match partial.rfind('/') {
            Some(i) => (&partial[..=i], &partial[i + 1..]),
            None => ("", partial),
        };
        let Ok(entries) = fs::read_dir(if dir.is_empty() { "." } else { dir }) else {
            return Ok(vec![]);
        };

        let mut suggestions: Vec<String> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                // Hide dotfiles unless the user started typing a '.'.
                if !name.starts_with(prefix) || (name.starts_with('.') && !prefix.starts_with('.')) {
                    return None;
                }
                let slash = if entry.path().is_dir() { "/" } else { "" };
                Some(format!("{dir}{name}{slash}"))
            })
            .collect();
        suggestions.sort();
        suggestions.truncate(15);
        Ok(suggestions)
    }

    fn get_completion(
        &mut self,
        input: &str,
        highlighted: Option<String>,
    ) -> Result<Replacement, CustomUserError> {
        let Some((before, _)) = split_mention(input) else {
            return Ok(None);
        };

        // Use the suggestion picked with the arrow keys, or the only match if there is one.
        let pick = match highlighted {
            Some(s) => s,
            None => match self.get_suggestions(input)?.as_slice() {
                [only] => only.clone(),
                _ => return Ok(None),
            },
        };
        Ok(Some(format!("{before}@{pick}")))
    }
}

/// Appends the contents of every `@file` in the message so the model can see them.
pub fn expand_mentions(input: &str) -> String {
    let mut out = input.to_string();
    for word in input.split_whitespace() {
        let Some(path) = word.strip_prefix('@') else {
            continue;
        };
        if !Path::new(path).is_file() {
            continue;
        }
        match fs::read_to_string(path) {
            Ok(content) => out.push_str(&format!("\n\n<file path=\"{path}\">\n{content}\n</file>")),
            Err(e) => eprintln!("Could not read {path}: {e}"),
        }
    }
    out
}

/// Makes model text safe to print. A model (or a file / web page it read) can put terminal
/// escape codes in its answer: "\x1b[2J" clears the screen, others recolour or hide text, or
/// write to the clipboard. Bidi characters (U+202E ...) make "rm -rf ~" look like something
/// else. Each such character is replaced with a visible '\u{FFFD}' so nothing hides silently.
/// Newlines and tabs are kept, and Windows line ends ("\r\n") become "\n" first; a lone '\r'
/// (which jumps back to the start of the line and can overwrite what is shown) is replaced.
pub fn for_terminal(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| {
            let hidden_control = c.is_control() && c != '\n' && c != '\t';
            let bidi = matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
            if hidden_control || bidi { '\u{FFFD}' } else { c }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_terminal_keeps_normal_text() {
        assert_eq!(for_terminal("hello\n\tworld ğüş"), "hello\n\tworld ğüş");
    }

    #[test]
    fn for_terminal_replaces_escape_codes_and_bidi() {
        assert_eq!(for_terminal("a\x1b[2Jb"), "a\u{FFFD}[2Jb");
        assert_eq!(for_terminal("x\u{202E}y\r"), "x\u{FFFD}y\u{FFFD}");
    }

    #[test]
    fn for_terminal_keeps_windows_line_ends_readable() {
        assert_eq!(for_terminal("one\r\ntwo"), "one\ntwo");
    }

    #[test]
    fn split_mention_ignores_emails() {
        assert_eq!(split_mention("me@mail.com"), None);
        assert_eq!(split_mention("look at @src/ma"), Some(("look at ", "src/ma")));
    }
}
