## gmail extractor

### Take a Gmail thread, spit it out as a Markdown file, easy peasy.

Built with Rust as a learning experience.

1. Download a Gmail thread as a printable HTML file:
   open the thread → click the printer icon ("Print all") → cancel the print dialog → `Ctrl+S` → "Web Page, HTML only".
2. Use the tool to make it into an MD file.
3. (Optional) Paste it into an AI chat to let it summarize the contents for you. :)

Install it with `cargo install --path .`

Run from any folder as `gmail_extract ~/Downloads/thread.html > thread.md`
