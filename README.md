# pastefix
Fix messy text copied from PDFs: joins wrapped lines, repairs split words, removes extra spaces.

    cargo run -- -i notes.txt

Limit: a real hyphen at a line end ("well-" / "known") is also removed. Use `-i` to check.
