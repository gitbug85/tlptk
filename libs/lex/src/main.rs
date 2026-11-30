use serde_json;
use std::env;
use std::fs;
use std::process;

// Separate content by the specified characters,
// discarding spaces except inside single quotes.
fn seperate(content: &str, characters: &str) -> Vec<String> {
    let mut nimi = String::new();
    let mut kulupu_nimi: Vec<String> = Vec::new();
    let mut quote: Option<char> = None;

    for c in content.chars() {
        if c == '\'' {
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

fn sitelen_lasina(kulupu_nimi: Vec<String>) -> Vec<String> {
    let mut kulupu_nimi_sin: Vec<String> = Vec::new();
    let mut in_sitelen_lasina = false;

    for nimi in kulupu_nimi {
        if nimi == "'" {
            in_sitelen_lasina = !in_sitelen_lasina;
        } else if in_sitelen_lasina {
            for c in nimi.chars() {
                if c == ' ' {
                    kulupu_nimi_sin.push("_".to_string());
                } else {
                    kulupu_nimi_sin.push(format!("letter-{}", c));
                }
            }
        } else {
            kulupu_nimi_sin.push(nimi);
        }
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

// Main lexer pipeline.
fn lex(content: &str) -> Vec<String> {
    let mut kulupu_nimi = seperate(content, "*& \n\t_[]'\".");

    kulupu_nimi = postfix_asterisk(kulupu_nimi);
    kulupu_nimi = assign_poki_nimi_glyphs(kulupu_nimi);
    kulupu_nimi = sitelen_lasina(kulupu_nimi);
    kulupu_nimi = replace_quotes(kulupu_nimi);
    kulupu_nimi = join_with_ampersand(kulupu_nimi);
    kulupu_nimi = remove_empty(kulupu_nimi);

    kulupu_nimi
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: program <path>");
        process::exit(1);
    }

    let path = &args[1];

    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!("Cannot read input file: {}", err);
            process::exit(1);
        }
    };

    let kulupu_nimi = lex(&content);

    let json_string = serde_json::to_string(&kulupu_nimi).expect("Failed to serialize JSON");

    println!("{}", json_string);
}
