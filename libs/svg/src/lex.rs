use std::env;
use std::fs;
use std::process;

// Separate content by the specified characters,
// discarding spaces except inside single quotes.
fn seperate(content: &str, characters: &str) -> Vec<String> {
    let mut nimi = String::new();
    let mut kulupu_nimi: Vec<String> = Vec::new();
    let mut quote: Option<char> = None;
    let mut previous = '\0';

    for c in content.chars() {
        // A backslash-escaped quote inside quotes doesn't end the quote
        let escaped = quote.is_some() && previous == '\\';
        previous = c;

        if c == '\'' && !escaped {
            if quote.is_none() {
                quote = Some(c);
            } else if quote == Some(c) {
                quote = None;
            }
        }

        if !characters.contains(c) {
            if c != ' ' || quote.is_some() {
                nimi.push(c);
            }
        } else {
            kulupu_nimi.push(nimi.clone());
            nimi.clear();

            if c != ' ' || quote.is_some() {
                kulupu_nimi.push(c.to_string());
            }
        }
    }

    if !nimi.is_empty() {
        kulupu_nimi.push(nimi);
    }

    kulupu_nimi
}

fn postfix_asterisk(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut last_nimi = String::new();

    for nimi in kulupu_nimi {
        if nimi == "*" {
            last_nimi.push_str(&nimi);

            kulupu_nimi_sin.pop();

            kulupu_nimi_sin.push(last_nimi.clone());
        } else {
            last_nimi = nimi.clone();
            kulupu_nimi_sin.push(nimi);
        }
    }

    kulupu_nimi_sin
}

fn assign_poki_nimi_glyphs(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut in_poki_nimi = false;
    let mut start = false;

    for nimi in kulupu_nimi {
        if nimi == "[" {
            start = true;
        } else if nimi == "]" {
            in_poki_nimi = false;

            let new_len = kulupu_nimi_sin.len().saturating_sub(2);
            kulupu_nimi_sin.truncate(new_len);

            kulupu_nimi_sin.push("&".to_string());
            kulupu_nimi_sin.push("teje+pi+nimi+poki".to_string());
        } else {
            if in_poki_nimi {
                kulupu_nimi_sin.push(nimi);
                kulupu_nimi_sin.push("&".to_string());
                kulupu_nimi_sin.push("meso+pi+nimi+poki".to_string());
            } else if start {
                kulupu_nimi_sin.push(nimi);
                kulupu_nimi_sin.push("&".to_string());
                kulupu_nimi_sin.push("soto+pi+nimi+poki".to_string());

                start = false;
                in_poki_nimi = true;
            } else {
                kulupu_nimi_sin.push(nimi);
            }
        }
    }

    kulupu_nimi_sin
}

fn replace_quotes(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut in_quote = false;

    for nimi in kulupu_nimi {
        if nimi == "\"" {
            if in_quote {
                kulupu_nimi_sin.push("to".to_string());
                in_quote = false;
            } else {
                kulupu_nimi_sin.push("te".to_string());
                in_quote = true;
            }
        } else {
            kulupu_nimi_sin.push(nimi);
        }
    }

    kulupu_nimi_sin
}

// Groups everything between single quotes into one lexeme.
// A backslash before a quote ("\'") puts a literal quote in the group.
fn sitelen_lasina(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut group: Option<String> = None;

    for nimi in kulupu_nimi {
        if nimi == "'" {
            match group.take() {
                None => group = Some(String::new()),
                Some(mut text) if text.ends_with('\\') => {
                    text.pop();
                    text.push('\'');
                    group = Some(text);
                }
                Some(text) => kulupu_nimi_sin.push(text),
            }
        } else if let Some(text) = group.as_mut() {
            text.push_str(&nimi);
        } else {
            kulupu_nimi_sin.push(nimi);
        }
    }

    // An unterminated quote still keeps what was typed
    if let Some(text) = group {
        kulupu_nimi_sin.push(text);
    }

    kulupu_nimi_sin
}

fn join_with_ampersand(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut i = 0;

    while i < kulupu_nimi.len() {
        if i + 2 < kulupu_nimi.len() && kulupu_nimi[i + 1] == "&" {
            kulupu_nimi_sin.push(format!("{}&{}", kulupu_nimi[i], kulupu_nimi[i + 2]));

            i += 3;
        } else {
            kulupu_nimi_sin.push(kulupu_nimi[i].clone());
            i += 1;
        }
    }

    kulupu_nimi_sin
}

fn remove_empty(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();

    for nimi in kulupu_nimi {
        if !nimi.is_empty() {
            kulupu_nimi_sin.push(nimi);
        }
    }

    kulupu_nimi_sin
}

// Words in registry order, starting at U+F1900 (same table as make_font.py)
// https://sona.pona.la/wiki/Under-ConScript_Unicode_Registry
const UCSUR_WORDS: &str = "a akesi ala alasa ale anpa ante anu awen e en esun ijo ike ilo insa jaki jan jelo jo kala kalama kama kasi ken kepeken kili kiwen ko kon kule kulupu kute la lape laso lawa len lete li lili linja lipu loje lon luka lukin lupa ma mama mani meli mi mije moku moli monsi mu mun musi mute nanpa nasa nasin nena ni nimi noka o olin ona open pakala pali palisa pan pana pi pilin pimeja pini pipi poka poki pona pu sama seli selo seme sewi sijelo sike sin sina sinpin sitelen sona soweli suli suno supa suwi tan taso tawa telo tenpo toki tomo tu unpa uta utala walo wan waso wawa weka wile namako kin oko kipisi leko monsuta tonsi jasima kijetesantakalu soko meso epiku kokosila lanpan n misikeke ku";

// The rarer words, starting at U+F19A0
const UCSUR_RARE_WORDS: &str = "pake apeja majuna powe linluwi kiki su isipin kamalawala kapesi melome mijomi misa nimisin nja oke omekapo puwa san taki te to unu usawi wa wuwojiti yupekosi";

// Finds the UCSUR codepoint for a nimi, if it has one
fn ucsur_codepoint(nimi: &str) -> Option<u32> {
    // Names that differ from the registry name
    let nimi = match nimi {
        "ali" => "ale",
        "misike" => "misikeke",
        "kije" => "kijetesantakalu",
        other => other,
    };

    match nimi {
        "." => return Some(0xF199C),                    // MIDDLE DOT
        "sewi*" => return Some(0xF198C),                // ALTERNATE SEWI
        "soto+pi+nimi+poki" => return Some(0xF1990),    // START OF CARTOUCHE
        "teje+pi+nimi+poki" => return Some(0xF1991),    // END OF CARTOUCHE
        "meso+pi+nimi+poki" => return Some(0xF1992),    // COMBINING CARTOUCHE EXTENSION
        _ => {}
    }

    if let Some(i) = UCSUR_WORDS.split_whitespace().position(|w| w == nimi) {
        return Some(0xF1900 + i as u32);
    }

    UCSUR_RARE_WORDS
        .split_whitespace()
        .position(|w| w == nimi)
        .map(|i| 0xF19A0 + i as u32)
}

// Applies `replace` to every lexeme outside single quotes. Anything inside
// quotes is left alone, since that's latin text.
fn map_outside_quotes<F>(kulupu_nimi: Vec<String>, replace: F) -> Vec<String>
where
    F: Fn(&str) -> Option<String>,
{
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut in_quote = false;
    let mut previous_ends_with_backslash = false;

    for nimi in kulupu_nimi {
        let escaped = in_quote && previous_ends_with_backslash;
        previous_ends_with_backslash = nimi.ends_with('\\');

        if nimi == "'" && !escaped {
            in_quote = !in_quote;
            kulupu_nimi_sin.push(nimi);
        } else if in_quote {
            kulupu_nimi_sin.push(nimi);
        } else {
            match replace(&nimi) {
                Some(replacement) => kulupu_nimi_sin.push(replacement),
                None => kulupu_nimi_sin.push(nimi),
            }
        }
    }

    kulupu_nimi_sin
}

// Replaces each recognized nimi with its UCSUR character.
fn nimi_to_ucsur(kulupu_nimi: Vec<String>) -> Vec<String> {
    map_outside_quotes(kulupu_nimi, |nimi| {
        ucsur_codepoint(nimi)
            .and_then(char::from_u32)
            .map(|c| c.to_string())
    })
}

// The registry has no digits, so 0-9 live in the private use area.
// Keep in sync with DIGIT_BASE in make_font.py.
const UCSUR_DIGITS_START: u32 = 0xE100;

// Replaces the digits 0-9 with their font glyphs (outside single quotes).
fn digits_to_ucsur(kulupu_nimi: Vec<String>) -> Vec<String> {
    map_outside_quotes(kulupu_nimi, |nimi| {
        if !nimi.chars().any(|c| c.is_ascii_digit()) {
            return None;
        }

        Some(
            nimi.chars()
                .map(|c| match c.to_digit(10) {
                    Some(digit) if c.is_ascii_digit() => {
                        char::from_u32(UCSUR_DIGITS_START + digit).unwrap_or(c)
                    }
                    _ => c,
                })
                .collect(),
        )
    })
}

// Prints the lexemes after a step, for debugging.
// Only when TLPTK_DEBUG is set: printing every step on every keystroke is slow.
// Use TLPTK_DEBUG=1 cargo run
fn debug_print_lexemes(step: &str, kulupu_nimi: &[String]) {
    if std::env::var_os("TLPTK_DEBUG").is_some() {
        println!("{}: {:?}", step, kulupu_nimi);
    }
}

pub fn lex(content: &str) -> Vec<String> {
    let mut kulupu_nimi = seperate(content, "*& \n\t_[]'\".:;<>+-/*^%");
    debug_print_lexemes("seperate", &kulupu_nimi);

    kulupu_nimi = postfix_asterisk(kulupu_nimi);
    debug_print_lexemes("postfix_asterisk", &kulupu_nimi);

    kulupu_nimi = assign_poki_nimi_glyphs(kulupu_nimi);
    debug_print_lexemes("assign_poki_nimi_glyphs", &kulupu_nimi);

    kulupu_nimi = replace_quotes(kulupu_nimi);
    debug_print_lexemes("replace_quotes", &kulupu_nimi);

    kulupu_nimi = nimi_to_ucsur(kulupu_nimi);
    debug_print_lexemes("nimi_to_ucsur", &kulupu_nimi);

    kulupu_nimi = digits_to_ucsur(kulupu_nimi);
    debug_print_lexemes("digits_to_ucsur", &kulupu_nimi);

    kulupu_nimi = sitelen_lasina(kulupu_nimi);
    debug_print_lexemes("sitelen_lasina", &kulupu_nimi);

    kulupu_nimi = join_with_ampersand(kulupu_nimi);
    debug_print_lexemes("join_with_ampersand", &kulupu_nimi);

    kulupu_nimi = remove_empty(kulupu_nimi);
    debug_print_lexemes("remove_empty", &kulupu_nimi);

    kulupu_nimi
}
