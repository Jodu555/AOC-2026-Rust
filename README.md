# AOC 2026 - Rust

This is the first time I actually stuck around. TBH, the 12 days were a lot better for me; I had the motivation to finish it.
I really enjoyed the puzzles. Most of my difficulties came from me not being too Rust-proficient, but I would say that worked itself out around day 4–5, since most problems are similar in spirit and you don't always need that deep of a knowledge of the language itself.

## Some noteworthy details that surprised me while using Rust: positive (+) and negative (-)

- (+) Enums are genuinely miles ahead of other languages I have tried thus far. Java more or less fits, but it's not even close.
- (+) The `impl` and Trait system is so easy to think and reason about. I am in love with the fact that the Standard Library has a queue built in; this saved me more than once.
- (+) String manipulation is insanely powerful, as is parsing.
- (+) The ease of parsing a string into an enum and matching against it.
- (+) The `match` keyword is the most powerful thing in these puzzles.
- (-) I normally do not feel any kind of way about language syntax, despite Python. But holy god, who decided on not putting parentheses around `if`??
  - I have written too many C-style languages to not automatically type `if()`; that's a motion so committed to my brain that it was actually frustrating at times.
- (-) This is not really a negative—more that I still have no intuition or feeling for it—but macros are a blessing in disguise: if they do what I want, nice; if not, hell.
  - Especially since my editor does not give me any type of autocomplete inside, for example, `println!` or `format!`. I'd like to just get the vars in the scope or struct fields.
- (-) Also not really a negative, just due to a lack of knowledge: Strings are powerful, but all those different types are sometimes a bit tricky, though the conversion functions are adequately named.

> All in all, I understand why Rust enums are so hyped, and their OOP syntax is one of the nicest and cleanest, especially coming from Java—10/10 would recommend.

Advent of Code is just a banger. Thank you to all who have worked hard for us to just have fun: the creator, Eric, and all the testers who make sure we don't get anything that makes us prematurely bald.

Congrats to all of the participants. I enjoyed my stay.
