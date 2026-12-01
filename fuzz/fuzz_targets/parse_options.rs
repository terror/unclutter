#![no_main]

use {
  arbitrary::Arbitrary,
  libfuzzer_sys::fuzz_target,
  unclutter::{Parser, ParserOptions},
};

#[derive(Arbitrary, Debug)]
struct Input<'a> {
  base_url: Option<&'a str>,
  classes_to_preserve: Vec<&'a str>,
  keep_classes: bool,
  link_density_bias: f64,
  max_elements: Option<usize>,
  min_text_length: usize,
  n_top_candidates: usize,
  use_json_ld: bool,
  html: &'a str,
}

fuzz_target!(|input: Input| {
  let options = ParserOptions {
    classes_to_preserve: input
      .classes_to_preserve
      .into_iter()
      .map(str::to_string)
      .collect(),
    keep_classes: input.keep_classes,
    link_density_bias: input.link_density_bias,
    max_elements: input.max_elements,
    min_text_length: input.min_text_length,
    n_top_candidates: input.n_top_candidates,
    use_json_ld: input.use_json_ld,
  };

  if let Ok(parser) = Parser::new(input.html, input.base_url, options) {
    let _ = parser.parse();
  }
});
