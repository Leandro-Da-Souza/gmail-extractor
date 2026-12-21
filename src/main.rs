use scraper::{ElementRef, Html, Selector};
use std::fmt;
use std::fs::read_to_string;
use std::process::ExitCode;

const BOILERPLATE: &[&str] = &[
    "sent from my iphone",
    "sent from my android",
    "sent from outlook",
    "get outlook for",
    "this email and any attachments are confidential",
    "please consider the environment before printing",
    "[quoted text hidden]",
    "you are receiving this email because",
    "unsubscribe",
    "sign in to github",
    "notification settings",
    "skickat från min iphone",
    "[citerad text är dold]",
];

#[derive(Debug)]
enum MailError {
    ThreadError(String),
    FileError(String),
}

impl fmt::Display for MailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MailError::ThreadError(error) => write!(f, "ThreadError: {error}"),
            MailError::FileError(error) => write!(f, "FileError: {error}"),
        }
    }
}

#[derive(Debug)]
struct Message {
    sender: String,
    timestamp: String,
    recipient: String,
    content: String,
}

#[derive(Debug)]
struct Attachment {
    name: String,
    url: String,
}

#[derive(Debug)]
struct Thread {
    subject: String,
    attachments: Vec<Attachment>,
    messages: Vec<Message>,
}

fn format_message(message: &Message, index: usize) -> String {
    let fields = [
        ("From", &message.sender),
        ("To", &message.recipient),
        ("Date", &message.timestamp),
    ];

    let mut s = format!("## Message {}", index + 1);
    s.push_str("\n\n");

    for (label, value) in fields {
        if !value.is_empty() {
            s.push_str(&format!("**{}:** {}\n", label, value));
        }
    }

    if !message.content.is_empty() {
        s.push('\n');
        s.push_str(&message.content);
    }

    s.push_str("\n\n");
    s.push_str("---");
    s.push_str("\n\n");

    s
}

fn thread_to_markdown(thread: &Thread) -> Result<String, MailError> {
    if thread.messages.is_empty() {
        return Err(MailError::ThreadError("No Messages found".to_string()));
    }

    let subject = if thread.subject.is_empty() {
        "(no subject)"
    } else {
        thread.subject.as_str()
    };

    // Heading
    let mut s = String::from("# Mail Thread");

    s.push_str("\n\n");

    s.push_str(&format!("**Subject:** {}", subject));
    s.push('\n');

    s.push_str(&format!("**Messages:** {}", thread.messages.len()));
    s.push_str("\n\n");

    // Messages
    for (index, message) in thread.messages.iter().enumerate() {
        s.push_str(&format_message(message, index));
    }

    Ok(s)
}

fn remove_boilerplate(content: &str, phrases: &[&str]) -> String {
    let mut kept = Vec::new();
    let lower_phrases: Vec<String> = phrases.iter().map(|p| p.to_lowercase()).collect();

    // if one of the phrases appears in the current line, we do not want that line nosireebob
    for line in content.lines() {
        let lower_line = line.to_lowercase();
        let found = lower_phrases
            .iter()
            .any(|p| lower_line.contains(p.as_str()));

        if !found {
            kept.push(line);
        }
    }

    kept.join("\n")
}

fn remove_quotes(content: &str) -> String {
    let mut kept = Vec::new();

    for line in content.lines() {
        let lower = line.trim().to_lowercase();
        let is_quote = lower.starts_with('>');
        let is_reply_header = lower.starts_with("on ") && lower.ends_with("wrote:");

        if !(is_quote || is_reply_header) {
            kept.push(line)
        }
    }

    kept.join("\n")
}

fn remove_noise_lines(content: &str) -> String {
    let mut kept = Vec::new();

    for line in content.lines() {
        let is_empty = line.trim().is_empty();
        let has_text = line.chars().any(|c| c.is_alphanumeric());

        if is_empty || has_text {
            kept.push(line)
        }
    }

    kept.join("\n")
}

fn clean_content(content: &str, phrases: &[&str]) -> String {
    let sin_boilerplate = remove_boilerplate(content, phrases);
    let sin_quotes = remove_quotes(&sin_boilerplate);
    remove_noise_lines(&sin_quotes)
}

fn clean_thread(thread: &mut Thread, phrases: &[&str]) {
    for message in thread.messages.iter_mut() {
        message.content = clean_content(&message.content, phrases);
    }
}

fn parse_file(path: &str) -> Result<Thread, MailError> {
    let contents = read_to_string(path)
        .map_err(|x| MailError::FileError(format!("Could not read file: {}", x)))?;

    let html = Html::parse_document(&contents);

    let subject = first_text(html.root_element(), "title");
    let subject = subject
        .strip_prefix("Gmail - ")
        .unwrap_or(&subject)
        .to_string();

    let message_selector =
        Selector::parse("table.message").expect("Invalid selector for message tables.");
    let message_tables = html.select(&message_selector);
    let mut messages = Vec::new();

    for message in message_tables {
        messages.push(parse_message(message));
    }

    if messages.is_empty() {
        return Err(MailError::ThreadError(
            "No messages found, is this a Gmail print view?".to_string(),
        ));
    }

    Ok(Thread {
        subject,
        attachments: Vec::new(),
        messages,
    })
}

fn first_text(element: ElementRef<'_>, css: &str) -> String {
    let selector =
        Selector::parse(css).unwrap_or_else(|e| panic!("Invalid CSS selector {css}: {e:?}"));
    let first = element.select(&selector).next();

    if let Some(el) = first {
        el.text().collect::<String>()
    } else {
        String::new()
    }
}

fn all_text(element: ElementRef<'_>, css: &str) -> Vec<String> {
    let selector =
        Selector::parse(css).unwrap_or_else(|e| panic!("Invalid CSS selector {css}: {e:?}"));
    element
        .select(&selector)
        .map(|el| el.text().collect::<String>())
        .collect()
}

fn body_text(element: ElementRef<'_>) -> String {
    // first table in table.message contains the body text
    let selector = Selector::parse("table").expect("Invalid CSS selector: table");
    let body = element.select(&selector).next();

    if let Some(table) = body {
        table
            .text()
            .map(|piece| piece.trim())
            .filter(|piece| !piece.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        String::new()
    }
}

fn parse_message(table: ElementRef<'_>) -> Message {
    Message {
        sender: first_text(table, "td"),
        timestamp: first_text(table, "td[align=right]"),
        recipient: all_text(table, ".recipient div:not(.replyto)").join("; "),
        content: body_text(table),
    }
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("Usage: gmail_extract <file.html>");
        return ExitCode::FAILURE;
    };

    let mut thread = match parse_file(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    clean_thread(&mut thread, BOILERPLATE);

    match thread_to_markdown(&thread) {
        Ok(markdown) => {
            println!("{markdown}");
        }
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
