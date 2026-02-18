pub(crate) fn postprocess_transcription(text: String) -> String {
    // Issue: sometimes it's a short message and I don't want a period at the end of the sentence
    // Solution: if there's only one period, remove it
    if !text.ends_with('.') {
        return text;
    }

    let text_before_last_char = &text[..text.len() - 1];
    if text_before_last_char.contains('.') {
        return text;
    }
    return text_before_last_char.to_string();
}

#[cfg(test)]
mod tests {
    use super::postprocess_transcription;

    fn test_case(input: &str, expected: &str) {
        assert_eq!(postprocess_transcription(input.to_string()), expected);
    }

    #[test]
    fn removes_single_trailing_period() {
        test_case("Hello.", "Hello");
    }

    #[test]
    fn leaves_no_period_unchanged() {
        test_case("Hello", "Hello");
    }

    #[test]
    fn preserves_multiple_periods() {
        test_case("Dr. Smith.", "Dr. Smith.");
        test_case("Hello. World.", "Hello. World.");
        test_case("Wait...", "Wait...");
    }

    #[test]
    fn preserves_period_not_at_end() {
        test_case("Dr. Smith", "Dr. Smith");
        test_case("A.M. now", "A.M. now");
    }

    #[test]
    fn handles_edge_cases() {
        test_case("", "");
        test_case(".", "");
        test_case("Hello .", "Hello ");
    }
}
