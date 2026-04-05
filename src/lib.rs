#![doc = include_str!("../README.md")]

/// An enum representing either [`Box<T>`] or `&'static T`.
///
/// When initialized, it is made immutable because the static T
/// is immutable.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefOrBox<T: ?Sized + 'static> {
	Ref(&'static T),
	#[cfg(feature = "box")]
	Box(Box<T>),
}

impl<T: ?Sized> core::ops::Deref for RefOrBox<T> {
	type Target = T;

	fn deref(&self) -> &Self::Target {
		match self {
			RefOrBox::Ref(r) => r,
			#[cfg(feature = "box")]
			RefOrBox::Box(b) => b,
		}
	}
}

impl<T: ?Sized> RefOrBox<T> {
	/// Converts to `&'static T` by leaking [Boxes](Box).
	pub fn leak(rob: Self) -> &'static T {
		match rob {
			RefOrBox::Ref(r) => r,
			#[cfg(feature = "box")]
			RefOrBox::Box(b) => Box::leak(b),
		}
	}
	/// Converts to [`Box<T>`] by cloning and boxing `&'static T`.
	pub fn boxed(rob: Self) -> Box<T>
	where
		T: Clone,
	{
		match rob {
			RefOrBox::Ref(r) => Box::new(r.clone()),
			RefOrBox::Box(b) => b,
		}
	}
	/// Same as `Self::Ref()`.
	pub const fn from_ref(r: &'static T) -> Self {
		Self::Ref(r)
	}
	/// Same as `Self::Box()`.
	#[cfg(feature = "box")]
	pub const fn from_box(b: Box<T>) -> Self {
		Self::Box(b)
	}
}

impl<T> RefOrBox<T> {
	/// Same as `Self::Box(Box::new(t))`
	#[cfg(feature = "box")]
	pub fn new_box(t: T) -> Self {
		Self::Box(Box::new(t))
	}
}

impl<T: ?Sized> From<&'static T> for RefOrBox<T> {
	fn from(value: &'static T) -> Self {
		Self::Ref(value)
	}
}

#[cfg(feature = "box")]
impl<T: ?Sized> From<Box<T>> for RefOrBox<T> {
	fn from(value: Box<T>) -> Self {
		Self::Box(value)
	}
}

impl<T: ?Sized> core::fmt::Pointer for RefOrBox<T> {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			RefOrBox::Ref(r) => core::fmt::Pointer::fmt(r, f),
			#[cfg(feature = "box")]
			RefOrBox::Box(b) => core::fmt::Pointer::fmt(b, f),
		}
	}
}

impl<T: core::fmt::Display + ?Sized> core::fmt::Display for RefOrBox<T> {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		core::ops::Deref::deref(self).fmt(f)
	}
}

impl<T: ?Sized> core::borrow::Borrow<T> for RefOrBox<T> {
	fn borrow(&self) -> &T {
		&**self
	}
}

impl<T: ?Sized> AsRef<T> for RefOrBox<T> {
	fn as_ref(&self) -> &T {
		&**self
	}
}

impl<T: ?Sized> Unpin for RefOrBox<T> {}

impl<E: core::error::Error> core::error::Error for RefOrBox<E> {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		core::ops::Deref::deref(self).source()
	}

	fn description(&self) -> &str {
		#[allow(deprecated)]
		core::ops::Deref::deref(self).description()
	}

	fn cause(&self) -> Option<&dyn std::error::Error> {
		#[allow(deprecated)]
		core::ops::Deref::deref(self).cause()
	}
}