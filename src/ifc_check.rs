//! The compile-time check behind the file-name rule (see ARCHITECTURE.md):
//! a file `*_ifc.rs` declares an interface and holds no function body.
//!
//! [`declarations_only`] is a `const fn`: the compiler itself runs it over the text of each
//! interface file (see `interface_mod!` in `psu_data_transport.rs`), so a function body in an
//! interface file stops the build - no test run, no script, no extra tool.
//!
//! It reads text, it does not parse Rust: comments, string literals (also raw ones) and
//! character literals are skipped, and after every `fn` that starts a function - the keyword
//! followed by a name, not the pointer type `fn(u8)` - the next `;` (a declaration) or `{` (a
//! body) decides. That catches the mistake it is meant for. Known limits: code that hides a body
//! inside a macro call passes; a declaration with a `{ }` block inside its signature (a const
//! expression) is refused.

//**************************************************************
// is_ident_byte
//**************************************************************
/// True for a byte that can be part of an identifier (so `fn` inside `fnord` is no keyword).
const fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
// is_ident_byte END *******************************************

//**************************************************************
// raw_string_end
//**************************************************************
/// If a raw string literal (`r"..."`, `r#"..."#`, also after `b` or `c`) starts at `start`, the index
/// just behind it (the end of the text if it is not closed); otherwise `start`.
const fn raw_string_end(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    if bytes[start] != b'r' {
        return start;
    }
    // `r` must begin a token: not the tail of an identifier (but `br"..."` and `cr"..."` are
    // raw strings).
    if start > 0 && is_ident_byte(bytes[start - 1]) {
        let after_prefix = (bytes[start - 1] == b'b' || bytes[start - 1] == b'c')
            && (start < 2 || !is_ident_byte(bytes[start - 2]));
        if !after_prefix {
            return start;
        }
    }
    let mut i = start + 1;
    let mut hashes = 0;
    while i < len && bytes[i] == b'#' {
        hashes += 1;
        i += 1;
    }
    if i >= len || bytes[i] != b'"' {
        return start; // e.g. the raw identifier r#type, or a plain name starting with r
    }
    i += 1;
    // The literal ends at a quote followed by as many `#` as it started with.
    while i < len {
        if bytes[i] == b'"' {
            let mut seen = 0;
            while seen < hashes && i + 1 + seen < len && bytes[i + 1 + seen] == b'#' {
                seen += 1;
            }
            if seen == hashes {
                return i + 1 + hashes;
            }
        }
        i += 1;
    }
    len
}
// raw_string_end END ******************************************

//**************************************************************
// char_literal_end
//**************************************************************
/// For the `'` at `start`: if it opens a character literal (`'x'`, `'\n'`, `'"'`), the index
/// just behind the literal; if it starts a lifetime or a label (`'a`), `start + 1`.
const fn char_literal_end(bytes: &[u8], start: usize) -> usize {
    let len = bytes.len();
    if start + 1 >= len {
        return len;
    }
    let first = bytes[start + 1];
    if first == b'\\' {
        // Escaped: skip the backslash and the escaped character, then on to the closing quote.
        let mut i = start + 3;
        while i < len && bytes[i] != b'\'' {
            i += 1;
        }
        return if i < len { i + 1 } else { len };
    }
    // One character: 1 to 4 bytes in UTF-8, told by its first byte.
    let width = if first < 0x80 {
        1
    } else if first < 0xE0 {
        2
    } else if first < 0xF0 {
        3
    } else {
        4
    };
    let close = start + 1 + width;
    if close < len && bytes[close] == b'\'' {
        close + 1
    } else {
        start + 1
    }
}
// char_literal_end END ****************************************

//**************************************************************
// starts_function
//**************************************************************
/// True if the keyword `fn` stands at `start` and begins a function: followed by white space
/// and a name. False for `fn` inside a longer word, the raw identifier `r#fn`, and the pointer
/// type `fn(u8) -> u8`.
const fn starts_function(bytes: &[u8], start: usize) -> bool {
    let len = bytes.len();
    if start + 2 >= len || bytes[start] != b'f' || bytes[start + 1] != b'n' {
        return false;
    }
    if start > 0 && (is_ident_byte(bytes[start - 1]) || bytes[start - 1] == b'#') {
        return false;
    }
    if !bytes[start + 2].is_ascii_whitespace() {
        return false;
    }
    let mut i = start + 2;
    while i < len && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    // A name starts with a letter, `_`, or a non-ASCII character.
    i < len && (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' || bytes[i] >= 0x80)
}
// starts_function END *****************************************

//**************************************************************
// declarations_only
//**************************************************************
/// True if `text` (the content of a Rust file) holds no function body: every function ends in
/// `;`. A method with a default body in a trait counts as a body.
pub(crate) const fn declarations_only(text: &str) -> bool {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    // After the start of a function: waiting for `;` (declaration) or `{` (body).
    let mut in_fn = false;
    while i < len {
        let byte = bytes[i];
        let next = if i + 1 < len { bytes[i + 1] } else { 0 };
        if byte == b'/' && next == b'/' {
            // Line comment (also `///` and `//!` documentation): skip to the end of the line.
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
        } else if byte == b'/' && next == b'*' {
            // Block comment: skip to the closing `*/`.
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i += 2;
        } else if raw_string_end(bytes, i) != i {
            i = raw_string_end(bytes, i);
        } else if byte == b'"' {
            // String literal: skip to the closing quote, stepping over escaped characters.
            i += 1;
            while i < len && bytes[i] != b'"' {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
        } else if byte == b'\'' {
            i = char_literal_end(bytes, i);
        } else if in_fn {
            if byte == b'{' {
                return false;
            }
            if byte == b';' {
                in_fn = false;
            }
            i += 1;
        } else if starts_function(bytes, i) {
            in_fn = true;
            i += 2;
        } else {
            i += 1;
        }
    }
    true
}
// declarations_only END ***************************************
