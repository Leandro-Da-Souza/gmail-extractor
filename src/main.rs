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

fn extract_message(message: &Message, index: usize) -> String {
    let list = [
        ("From", &message.sender),
        ("To", &message.recipient),
        ("Date", &message.timestamp),
    ];

    let mut s = format!("## Message: {}.", index + 1);
    s.push_str("\n\n");

    for (label, value) in list {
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

fn main() {
    let email = Thread {
        subject: String::from("Fired"),
        messages: vec![
            Message {
                sender: String::from("Corporate@gmail.com"),
                timestamp: String::from("Friday eventing"),
                recipient: String::from("Office.monkey@gmail.com"),
                content: String::from(
                    "We am sorry to say, but we have to let you go monkey, your performance is bad",
                ),
            },
            Message {
                sender: String::from("Office.monkey@gmaail.com"),
                timestamp: String::from("Monday morning"),
                recipient: String::from("Corporate@gmail.com"),
                content: String::from("OH OH OH AH AH AH"),
            },
        ],
        attachments: vec![],
    };

    let message: String = extract_message(&email.messages[0], 0);

    println!("{}", message);
}
