//! Synchronous validation for controlled forms. No values are stored in a global.
use gpui::SharedString;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

type Rule = Rc<dyn Fn(&str) -> Option<SharedString>>;
/// A reusable ordered chain of field checks. The first failing rule supplies the message.
///
/// ```
/// use gpui_flowbite::Validator;
/// let name = Validator::default().required("Enter a name").min_length(2, "Too short");
/// assert_eq!(name.check(" ").unwrap().as_ref(), "Enter a name");
/// assert!(name.check("Ana").is_none());
/// ```
#[derive(Clone, Default)]
pub struct Validator(Vec<Rule>);
impl Validator {
    /// Reject empty or whitespace-only input.
    pub fn required(self, message: impl Into<SharedString>) -> Self {
        self.rule(|s| !s.trim().is_empty(), message)
    }
    /// Count user-perceived characters, so combining marks do not inflate the length.
    pub fn min_length(self, n: usize, message: impl Into<SharedString>) -> Self {
        self.rule(move |s| s.graphemes(true).take(n).count() == n, message)
    }
    /// Accept the input when the supplied predicate returns true.
    pub fn rule(
        mut self,
        check: impl Fn(&str) -> bool + 'static,
        message: impl Into<SharedString>,
    ) -> Self {
        let message = message.into();
        self.0
            .push(Rc::new(move |s| (!check(s)).then(|| message.clone())));
        self
    }
    /// Run the same checks on submit that a field runs when displayed.
    pub fn check(&self, text: &str) -> Option<SharedString> {
        self.0.iter().find_map(|f| f(text))
    }
}
