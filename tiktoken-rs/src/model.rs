//! Context windows for OpenAI models.

/// Returns the context size of a specified model.
///
/// The context size represents the maximum number of tokens a model can process in a single input.
/// This function checks the model name and returns the corresponding context size.
/// For unlisted releases this may be an estimate. See [`estimated_from`] for
/// the source of a version-based estimate and confirm limits before budgeting.
/// See <https://platform.openai.com/docs/models> for up-to-date information.
///
/// # Arguments
///
/// * `model` - A string slice that holds the name of the model.
///
/// # Examples
///
/// ```
/// use tiktoken_rs::model::get_context_size;
/// let model = "gpt-4-32k";
/// let context_size = get_context_size(model);
/// assert_eq!(context_size, Some(32768));
/// ```
///
/// # Returns
///
/// Returns `None` if the model is not recognized. Callers should handle this case
/// explicitly rather than assuming a default context size.
pub fn get_context_size(model: &str) -> Option<usize> {
    crate::catalog::context(model)
}

/// Return the earlier GPT model used to estimate an unlisted release.
///
/// This only identifies version-based estimates. A `None` result also covers
/// family prefix matches and unknown names, so it does not verify availability.
/// Registered models and their supported dated snapshots take precedence.
pub fn estimated_from(model: &str) -> Option<&'static str> {
    crate::catalog::estimated_from(model)
}
