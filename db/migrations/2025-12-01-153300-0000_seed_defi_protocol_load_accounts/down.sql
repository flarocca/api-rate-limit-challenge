DELETE FROM rate_limits
WHERE account_id LIKE 'defi_protocol_load_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'perf_test_account_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id = 'rate_limit_test_account'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'sustained_test_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'memory_test_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE (
    account_id LIKE 'large_payload_test_small_%' OR
    account_id LIKE 'large_payload_test_medium_%' OR
    account_id LIKE 'large_payload_test_large_%' OR
    account_id LIKE 'large_payload_test_xlarge_%'
) AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE (
    account_id LIKE 'mixed_small_%' OR
    account_id LIKE 'mixed_medium_%' OR
    account_id LIKE 'mixed_large_%' OR
    account_id LIKE 'mixed_batch_%'
) AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'client_integration_test_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'db_stress_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'client_test_queue_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'client_test_rate_limit_%'
  AND limit_type = 'TBD';

DELETE FROM rate_limits
WHERE account_id LIKE 'premium_test_rate_limit_%'
  AND limit_type = 'TBD';
