//! Runtime tuning read from environment variables.
//!
//! `clap` with the `env` feature reads each variable, applies the default and
//! rejects malformed values with a clear error instead of silently falling
//! back to the default.

use clap::Parser;
use clap::builder::BoolishValueParser;
use std::num::NonZeroU32;

/// Server tuning. Every field can be set by its environment variable.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Config {
    /// Graceful shutdown timeout in seconds.
    #[arg(long, env = "SHUTDOWN_TIMEOUT_SECS", default_value_t = 30)]
    pub shutdown_timeout_secs: u64,

    /// Max HTTP request body size in bytes.
    #[arg(long, env = "MAX_REQUEST_BODY_BYTES", default_value_t = 1_048_576)]
    pub max_request_body_bytes: usize,

    /// Default per-IP rate limit (requests/sec).
    #[arg(long, env = "RATE_LIMIT_RPS", default_value = "100")]
    pub rate_limit_rps: NonZeroU32,

    /// Per-IP rate limit for read operations. Defaults to `RATE_LIMIT_RPS`.
    #[arg(long, env = "RATE_LIMIT_READ_RPS")]
    pub rate_limit_read_rps: Option<NonZeroU32>,

    /// Per-IP rate limit for write operations. Defaults to `RATE_LIMIT_RPS`.
    #[arg(long, env = "RATE_LIMIT_WRITE_RPS")]
    pub rate_limit_write_rps: Option<NonZeroU32>,

    /// Export API schemas to `schemas/` on startup.
    #[arg(long, env = "EXPORT_SCHEMAS", default_value_t = false, value_parser = BoolishValueParser::new(), action = clap::ArgAction::Set)]
    pub export_schemas: bool,

    #[command(flatten)]
    pub graphql: GraphqlConfig,
}

/// GraphQL schema limits.
#[derive(Debug, Clone, clap::Args)]
pub struct GraphqlConfig {
    /// Max GraphQL query depth.
    #[arg(long, env = "GRAPHQL_MAX_DEPTH", default_value_t = 15)]
    pub graphql_max_depth: usize,

    /// Max GraphQL query complexity.
    #[arg(long, env = "GRAPHQL_MAX_COMPLEXITY", default_value_t = 500)]
    pub graphql_max_complexity: usize,

    /// Enable GraphQL introspection (accepts true/false, 1/0, yes/no, on/off).
    #[arg(long, env = "GRAPHQL_INTROSPECTION", default_value_t = true, value_parser = BoolishValueParser::new(), action = clap::ArgAction::Set)]
    pub graphql_introspection: bool,
}

impl GraphqlConfig {
    /// Reads the GraphQL limits from the environment only (no argv).
    /// Exits with a clap error if a variable holds a malformed value.
    pub fn from_env() -> Self {
        #[derive(Parser)]
        struct Wrapper {
            #[command(flatten)]
            graphql: GraphqlConfig,
        }
        Wrapper::parse_from(["tmux-gateway"]).graphql
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Config, clap::Error> {
        Config::try_parse_from(std::iter::once("tmux-gateway").chain(args.iter().copied()))
    }

    #[test]
    fn defaults() {
        let c = parse(&[]).unwrap();
        assert_eq!(c.shutdown_timeout_secs, 30);
        assert_eq!(c.max_request_body_bytes, 1_048_576);
        assert_eq!(c.rate_limit_rps.get(), 100);
        assert!(c.rate_limit_read_rps.is_none());
        assert!(!c.export_schemas);
        assert_eq!(c.graphql.graphql_max_depth, 15);
        assert_eq!(c.graphql.graphql_max_complexity, 500);
        assert!(c.graphql.graphql_introspection);
    }

    #[test]
    fn zero_rps_is_rejected() {
        assert!(parse(&["--rate-limit-rps", "0"]).is_err());
        assert!(parse(&["--rate-limit-read-rps", "0"]).is_err());
    }

    #[test]
    fn malformed_number_is_rejected() {
        assert!(parse(&["--shutdown-timeout-secs", "abc"]).is_err());
        assert!(parse(&["--max-request-body-bytes", "1MB"]).is_err());
    }

    #[test]
    fn introspection_accepts_boolish_values() {
        for off in ["false", "False", "0", "no", "off"] {
            let c = parse(&["--graphql-introspection", off]).unwrap();
            assert!(!c.graphql.graphql_introspection, "{off} should disable");
        }
        assert!(parse(&["--graphql-introspection", "maybe"]).is_err());
    }
}
