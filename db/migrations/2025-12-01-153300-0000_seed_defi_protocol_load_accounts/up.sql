INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'defi_protocol_load_' || i::text AS account_id,
    'TBD'::text                        AS limit_type,
    20                                 AS max_requests,
    60                                 AS window_seconds
FROM generate_series(0, 99) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'perf_test_account_' || i::text AS account_id,
    'TBD'::text                       AS limit_type,
    20                                AS max_requests,
    60                                AS window_seconds
FROM generate_series(0, 19) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
VALUES (
    gen_random_uuid(),
    'rate_limit_test_account',
    'TBD',
    20,
    60
)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'sustained_test_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 49) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'memory_test_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 19) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_small_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 49) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_medium_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 49) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_large_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 49) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_xlarge_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 49) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_small_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 19) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_medium_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 9) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_large_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 4) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_batch_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 2) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_integration_test_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 50) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'db_stress_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 9) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_test_queue_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'premium_test_queue_' || i,
    'TBD',
    100,
    60
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_test_rate_limit_' || i,
    'TBD',
    20,
    60
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'premium_test_rate_limit_' || i,
    'TBD',
    100,
    60
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;
