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

    println!("Email: {:#?}", email);
}
