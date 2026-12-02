#[cfg(test)]
mod retirement_tests {
    use super::*;

    #[test]
    fn vacancy_retirement_preserves_diagnostic_and_requires_full_storage_grants() {
        let mut cursor = ArrayCreationVacancyCursor::new((1, 0, 1, 0));
        cursor.reserve(OverlapStorage::Nodes(2)).unwrap();
        cursor.reserve(OverlapStorage::Expires(2)).unwrap();
        cursor.groups.failure = Some("held diagnostic".into());
        cursor.begin_retirement();
        assert!(!cursor.retirement_ready());
        assert!(cursor.reserve(OverlapStorage::Nodes(4)).is_err());
        let bytes = cursor.next_release_bytes();
        assert!(bytes > 0);
        assert_eq!(cursor.release_storage(bytes - 1), 0);
        assert_eq!(cursor.next_release_bytes(), bytes);
        assert_eq!(cursor.take_retirement_diagnostic().as_deref(), Some("held diagnostic"));
        assert!(!cursor.retirement_ready());
        while cursor.next_release_bytes() > 0 {
            let bytes = cursor.next_release_bytes();
            assert_eq!(cursor.release_storage(bytes), bytes);
        }
        assert!(cursor.retirement_ready());
        assert!(cursor.take_retirement_diagnostic().is_none());
    }
}
