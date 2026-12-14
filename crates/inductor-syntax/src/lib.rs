mod inductor_actions {
    include!(concat!(env!("OUT_DIR"), "/grammar/inductor_actions.rs"));
}

rustemo::rustemo_mod!(inductor, "/grammar");

#[cfg(test)]
mod tests {
    use rustemo::Parser;

    #[test]
    fn parses_spike_grammar() {
        let result = crate::inductor::InductorParser::new().parse("42");
        assert!(result.is_ok());
    }
}
