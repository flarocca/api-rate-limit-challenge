INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'defi_protocol_load_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window_seconds
FROM generate_series(0, 100) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'perf_test_account_' || i::text AS account_id,
    'TBD'::text                     AS limit_type,
    100                             AS max_requests,
    60                              AS window_seconds
FROM generate_series(0, 50) AS s(i)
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
    'sustained_test_' || i::text AS account_id,
    'TBD'::text                  AS limit_type,
    100                          AS max_requests,
    60                           AS window_seconds
FROM generate_series(0, 100) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'memory_test_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 50) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_small_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window_seconds
FROM generate_series(0, 50) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_medium_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window_seconds
FROM generate_series(0, 50) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_large_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window_seconds
FROM generate_series(0, 50) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'large_payload_test_xlarge_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window
FROM generate_series(0, 50) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_small_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 20) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_medium_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 20) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_large_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 20) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'mixed_batch_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 20) AS s(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_integration_test_' || i::text AS account_id,
    'TBD'::text                      AS limit_type,
    20                               AS max_requests,
    60                               AS window_seconds
FROM generate_series(0, 50) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'db_stress_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 20) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_test_queue_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    20                       AS max_requests,
    60                       AS window_seconds
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'premium_test_queue_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                       AS window_seconds
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'client_test_rate_limit_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    20                        AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;

INSERT INTO rate_limits (id, account_id, limit_type, max_requests, window_seconds)
SELECT
    gen_random_uuid(),
    'premium_test_rate_limit_' || i::text AS account_id,
    'TBD'::text               AS limit_type,
    100                       AS max_requests,
    60                        AS window_seconds
FROM generate_series(0, 100) AS g(i)
ON CONFLICT (account_id, limit_type) DO NOTHING;
