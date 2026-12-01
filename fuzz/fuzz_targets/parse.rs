#![no_main]

use {
  libfuzzer_sys::fuzz_target,
  unclutter::{Parser, ParserOptions},
};

fuzz_target!(|html: &str| {
  let parser = Parser::new(
    html,
    Some("http://fakehost/test/page.html"),
    ParserOptions::default(),
  )
  .unwrap();

  let _ = parser.is_readable();

  let _ = parser.parse();
});
