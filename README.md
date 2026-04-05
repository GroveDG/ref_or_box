# Ref or Box

A simple crate containing the enum `RefOrBox<T>` which is either an `&'static T` or `Box<T>`.

When `T` is `dyn Trait`, this enum allows using both boxed trait objects and constant or static trait
objects without unnecessary allocations on statics or leaking on boxes.

In libraries, disabling the `box` feature disables the `Box` enum variant allowing the user
to only use statics and compile away the enum entirely, saving the byte of memory the discriminator
takes up.

## Example
```
use ref_or_box::RefOrBox;
use std::fmt::Display;

const CONST_STR: &'static str = "This is a constant string.";
const BOXED_DISPLAY: RefOrBox<dyn Display> = RefOrBox::from_ref(&CONST_STR);

let runtime_string: String = "This is a boxed string.".to_string();
let boxed_display: RefOrBox<dyn Display> = RefOrBox::from_box(Box::new(runtime_string));

println!("{BOXED_DISPLAY}");
println!("{boxed_display}");
```