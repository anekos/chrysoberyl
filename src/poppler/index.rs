
use std::default::Default;
use std::str::FromStr;

use crate::poppler::sys;
use crate::poppler::util;



#[derive(Debug, Default)]
pub struct Index {
    pub entries: Vec<IndexEntry>,
}

#[derive(Debug)]
pub struct IndexEntry {
    pub title: String,
    pub page: usize,
    pub child: Option<Index>,
}

#[derive(Clone, Debug, Copy)]
#[derive(Default)]
pub enum Format {
    #[default]
    Indented,
    OneLine,
    TwoLines,
}



impl Index {
    pub fn new(doc: *const sys::document_t, iter: *const sys::page_index_iter_t) -> Self {
        let mut result = Index::default();

        unsafe {
            loop {
                let action = sys::poppler_index_iter_get_action(iter);
                /* An entry without an action is not the end of the index, so it must not break the loop. */
                let entry = if action.is_null() {
                    None
                } else {
                    tap!(util::extract_action(action, doc).map(IndexEntry::from_action), sys::poppler_action_free(action))
                };

                let child_iter = sys::poppler_index_iter_get_child(iter);
                let child = if child_iter.is_null() {
                    None
                } else {
                    Some(tap!(Index::new(doc, child_iter), sys::poppler_index_iter_free(child_iter)))
                };

                match entry {
                    Some(mut entry) => {
                        entry.child = child;
                        result.entries.push(entry);
                    },
                    /* The entry itself has no usable destination (a separator, a JavaScript action, ...).
                     * Hoist its children so that the sub tree is not lost. */
                    None =>
                        if let Some(child) = child {
                            result.entries.extend(child.entries);
                        },
                }

                if sys::poppler_index_iter_next(iter) == 0 {
                    break;
                }
            }
        }

        result
    }

    pub fn write(&self, fmt: Format, separator: Option<&str>, out: &mut String) {
        use self::Format::*;

        match fmt {
            Indented =>
                write_indented(self, separator.unwrap_or(" = "), 0, out),
            OneLine =>
                write_one_line(self, separator.unwrap_or("="), out),
            TwoLines =>
                write_two_lines(self, out),
        }
    }
}


impl IndexEntry {
    pub fn from_action(action: util::Action) -> IndexEntry {
        let page = action.page;
        IndexEntry {
            title: action.title.unwrap_or_else(move || s!(page)),
            page,
            child: None
        }
    }
}



impl FromStr for Format {
    type Err = String;

    fn from_str(src: &str) -> Result<Self, String> {
        use self::Format::*;

        let result = match src {
            "1" | "one-line" | "one" | "o" => OneLine,
            "2" | "two-lines" | "two" | "t" => TwoLines,
            "indented" | "indent" | "i"  => Indented,
            _ => return Err(format!("Invalid format name: {}", src)),
        };
        Ok(result)
    }
}


fn write_indented(index: &Index, separator: &str, level: u8, out: &mut String) {
        let indent = "  ".repeat(level as usize);

        for entry in &index.entries {
            sprint!(out, &indent);
            sprintln!(out, "{:03}{}{}", entry.page, separator, entry.title);
            if let Some(ref child) = entry.child {
                write_indented(child, separator, level + 1, out);
            }
        }
}

fn write_one_line(index: &Index, separator: &str, out: &mut String) {
        for entry in &index.entries {
            sprintln!(out, "{}{}{}", entry.page, separator, entry.title);
            if let Some(ref child) = entry.child {
                write_one_line(child, separator, out);
            }
        }
}

fn write_two_lines(index: &Index, out: &mut String) {
        for entry in &index.entries {
            sprintln!(out, "{}", entry.page);
            sprintln!(out, "{}", entry.title);
            if let Some(ref child) = entry.child {
                write_two_lines(child, out);
            }
        }
}
