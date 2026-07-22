// Ownership & borrowing practice — covers Rust Book ch. 4.
//
// Every function below is a stub. Replace each `todo!()` with a real
// implementation, then run:
//
//     cargo test
//
// Work top to bottom; they get harder. Tests are at the bottom of the file —
// read them if you're unsure what a function is supposed to do.

// ---------------------------------------------------------------------------
// PART 1 — Shared borrows (&T). Read, don't touch.
// ---------------------------------------------------------------------------

/// Count the words in `text`. Words are separated by whitespace.
///
/// Hint: `text.split_whitespace()` gives you an iterator. `.count()` consumes it.
fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Return the LAST word of `text` as a slice pointing into `text`.
/// Return an empty slice if there are no words.
///
/// The book's `first_word` walks bytes manually — do this one the same way if
/// you want the practice, or reach for iterators. Either is fine.
///
/// Note there is no `String` in the signature: you are handing back a *view*
/// into memory you do not own.
fn last_word(text: &str) -> &str {
    todo!()
}

/// Return the longest word in `text`. On a tie, return the one that appears first.
/// Empty input returns an empty slice.
fn longest_word(text: &str) -> &str {
    todo!()
}

// ---------------------------------------------------------------------------
// PART 2 — Exclusive borrows (&mut T). Change the caller's value in place.
// ---------------------------------------------------------------------------

/// Uppercase `s` in place. The caller must see the change afterwards.
///
/// Hint: `s.to_uppercase()` returns a NEW String — it does not modify `s`.
/// To write through a `&mut`, you need `*s = ...`.
fn shout_in_place(s: &mut String) {
    todo!()
}

/// Swap the contents of `a` and `b`.
///
/// Try it by hand first and watch the borrow checker stop you. Then look up
/// `std::mem::swap`. Understanding *why* the manual version fails is the
/// whole point of this one.
fn swap_words(a: &mut String, b: &mut String) {
    todo!()
}

// ---------------------------------------------------------------------------
// PART 3 — Ownership. These MOVE their argument.
// ---------------------------------------------------------------------------

/// Take ownership of `s`, add "!" to the end, hand it back.
///
/// After calling this, the caller's original variable is gone — it was moved.
/// The test proves it by using only the returned value.
fn into_excited(s: String) -> String {
    todo!()
}

/// Take ownership of two Strings and join them with a space between.
fn join_owned(a: String, b: String) -> String {
    todo!()
}

// ---------------------------------------------------------------------------
// PART 4 — Put it together with a struct.
// ---------------------------------------------------------------------------

struct Book {
    title: String,
    author: String,
    pages: u32,
}

impl Book {
    /// Build a new Book. Takes ownership of both Strings.
    fn new(title: String, author: String, pages: u32) -> Book {
        todo!()
    }

    /// Borrow the title — no allocation, no copy.
    /// Think about why the return type is `&str` and not `String`.
    fn title(&self) -> &str {
        todo!()
    }

    /// A one-line summary, e.g. `The Hobbit by Tolkien (295 pages)`.
    /// This one HAS to allocate. Why? (Answer: no such string exists yet.)
    fn summary(&self) -> String {
        todo!()
    }

    /// Add `n` pages to this book, in place.
    fn add_pages(&mut self, n: u32) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// PART 5 — Compiler puzzles. No tests for these.
//
// Each block below is commented out and DOES NOT COMPILE. For each one:
//   1. Predict the error before uncommenting.
//   2. Uncomment it, run `cargo build`, read the real error.
//   3. Fix it with the SMALLEST change you can.
//   4. Re-comment it so the rest of the tests keep running.
// ---------------------------------------------------------------------------

fn puzzles() {
    // --- Puzzle 1 ---
    // let s1 = String::from("hello");
    // let s2 = s1;
    // println!("{s1}");

    // --- Puzzle 2 ---
    // let s = String::from("hello");
    // shout_in_place(&mut s);

    // --- Puzzle 3 ---
    // let mut s = String::from("hello");
    // let first = &s;
    // s.push_str(" world");
    // println!("{first}");

    // --- Puzzle 4: this one is subtle. What is `word` pointing at? ---
    // let mut s = String::from("hello world");
    // let word = last_word(&s);
    // s.clear();
    // println!("{word}");

    // --- Puzzle 5: why can't this one be fixed by adding `mut` anywhere? ---
    // fn dangle() -> &String {
    //     let s = String::from("hello");
    //     &s
    // }
}

fn main() {
    println!("Run `cargo test` to check your work.");
}

// ---------------------------------------------------------------------------
// TESTS — you shouldn't need to edit these.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_words() {
        assert_eq!(count_words("hello world"), 2);
        assert_eq!(count_words("one"), 1);
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("a b c d e"), 5);
    }

    #[test]
    fn test_last_word() {
        assert_eq!(last_word("hello world"), "world");
        assert_eq!(last_word("single"), "single");
        assert_eq!(last_word(""), "");
    }

    #[test]
    fn test_longest_word() {
        assert_eq!(longest_word("a bb ccc"), "ccc");
        assert_eq!(longest_word("ccc bb a"), "ccc");
        // tie -> first one wins
        assert_eq!(longest_word("aa bb"), "aa");
        assert_eq!(longest_word(""), "");
    }

    #[test]
    fn test_shout_in_place() {
        let mut s = String::from("hello");
        shout_in_place(&mut s);
        assert_eq!(s, "HELLO");
    }

    #[test]
    fn test_swap_words() {
        let mut a = String::from("first");
        let mut b = String::from("second");
        swap_words(&mut a, &mut b);
        assert_eq!(a, "second");
        assert_eq!(b, "first");
    }

    #[test]
    fn test_into_excited() {
        let s = String::from("wow");
        let result = into_excited(s);
        // `s` is unusable here — it was moved. Try adding `println!("{s}")`.
        assert_eq!(result, "wow!");
    }

    #[test]
    fn test_join_owned() {
        let a = String::from("Matěj");
        let b = String::from("Svoboda");
        assert_eq!(join_owned(a, b), "Matěj Svoboda");
    }

    #[test]
    fn test_book() {
        let mut book = Book::new(String::from("The Hobbit"), String::from("Tolkien"), 295);

        assert_eq!(book.title(), "The Hobbit");
        assert_eq!(book.summary(), "The Hobbit by Tolkien (295 pages)");

        book.add_pages(5);
        assert_eq!(book.pages, 300);

        // still usable — `title()` and `summary()` only borrowed it
        assert_eq!(book.author, "Tolkien");
    }
}
