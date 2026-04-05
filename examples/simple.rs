use ref_or_box::RefOrBox;
use std::fmt::Display;

const CONST_STR: &'static str = "This is a constant string.";
const BOXED_DISPLAY: RefOrBox<dyn Display> = RefOrBox::from_ref(&CONST_STR);

pub fn main() {
	let runtime_string: String = "This is a boxed string.".to_string();
	let boxed_display: RefOrBox<dyn Display> = RefOrBox::from_box(Box::new(runtime_string));

	println!("{BOXED_DISPLAY}");
	println!("{boxed_display}");
}