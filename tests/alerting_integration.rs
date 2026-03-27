//! Integration tests for the alerting system (Issue #113).
//!
//! Each test uses an isolated Prometheus registry so tests never interfere
//! with each other or the global registry.  Tests simulate metric threshold
//! breaches and verify that the resulting metric state matches the conditions
//! defined in monitoring/prometheus/rules/aframp_alerts.yml.
//!
//! Run: cargo test --features cache alerting_integration

#[cfg(test)]
mod alerting_integration {
    use prometheus::{
        register_counter_vec_with_registry, register_gauge_vec_with_registry,
        register_histogram_vec_with_registry, Encoder, Registry, TextEncoder,
    };

    // -----------------------------------------------------------------------
    // Registry helpers — each mirrors the production metric shape exactly
    // -----------------------------------------------------------------------

    fn reg() -> Registry {
        Registry::new()
    }

    fn http_requests(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_http_requests_total",
            "HTTP requests",
            &["method", "route", "status_code"],
            r
        )
        .unwrap()
    }

    fn cngn_transactions(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_cngn_transactions_total",
            "cNGN transactions",
            &["tx_type", "status"],
            r
        )
        .unwrap()
    }

    fn stellar_submissions(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_stellar_tx_submissions_total",
            "Stellar submissions",
            &["status"],
            r
        )
        .unwrap()
    }
    fn worker_errors(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_worker_errors_total", "Worker errors",
            &["worker", "error_type"], r
        ).unwrap()
    }
    fn worker_cycles(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_worker_cycles_total", "Worker cycles", &["worker"], r
        ).unwrap()
    }
    fn db_errors(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_db_errors_total", "DB errors", &["error_type"], r
        ).unwrap()
    }
    fn db_connections(r: &Registry) -> prometheus::GaugeVec {
        register_gauge_vec_with_registry!(
            "aframp_db_connections_active", "DB connections", &["pool"], r
        ).unwrap()
    }
    fn cache_hits(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_cach    fn worker_errors( hits", &["key_prefix"], r
        ).unwrap()
    }
    fn cache_misses(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_cache_misses_total        e misses", &["key_prefix"], r
       }
 unwrap()
    }
           register_counter_vec_with_registryetheus::CounterVec {
            "aframp_worker_cywith_registry!(
        ).unwrap()
    }
  _provider_failures_total", "Payment failures",
            &["provider",        register_counter_vec_with_registry!(
            ha            "aframp_db_err-> prometheus::Gaug        ).unwrap()
    }gauge_vec_with_registry!(
            "aframp_exchange_rate_last_updated_timestamp_seconds",
            "Exchange rate last updated", &["currency_pair"], r
        ).unwrap()
    }
    fn worker_last_cycle_ts(r: &Registry) -> prometheus::GaugeVec {
     }
 register_gau    ec        register_counter_vec_wiframp_worker_last_cycle_times            "aframp_c      "Worker last cycle        ).unwrap()
    }
 ).unwrap()
    }
    fn pending_stale(r: &Regi    ) -> prometheus    ug        register_counter_vec__vec_with_registry!(
                        "aframp_cache_misses_total                 "Stale pending transactions", &["tx_type"], r
        ).unwrap()
    }
    fn rate_limit_breaches(r: &Registry) -> prometheus::CounterVec {
        register_counter_vec_with_registry!(
            "aframp_rate_limit_breaches_total", "Rate limit breaches", &["endpoint"], r
               ha            "aframp_dbr: &Registry) -> String {
            }gauge_vec_wcoder::new();
        let mut buf = Vec::new();
        enc.en            "aframp_exchangeunw            "Exchange rate last updated", &["currency_paifn now_ts(        ).unwrap()
    }
    fn workerp() as f64 }

