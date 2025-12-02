For complete a complete guideline and definition, see original repository's [README](https://github.com/Squads-Grid/api-rate-limiting-assesment/blob/main/README.md)

# General considerations

For security reasons, I never ever execute a repo that is not mine, and this is not the exception.
I copy-pasted every single file from the original reposityr, reviewed it and passed through a sanity check with ChatGPT. This also implies
using a fresh version of the `Cargo.lock` file. I also updated dependencies to their latest versions in all cases.

For security as well, I changed port numbers to some random ones.

# Performance configurations

I took the requirements from `Phase 4: Performance tests` and tuned configurations such as thread pools sizes, timeouts, idle connections, etc, to match those requirements.
Some configurations such as tokio's number of threads were left untouched as the default is sufficient for my setup.

# Test completeness

I added a new migration to pre-insert accounts' rate limit information before running the tests, and I had to modify tests to account for this pre-inserted data.
If not, database is empty and tests fail due the api returning a 500 (it should return a 404 instead, but that I am not handling that error case).

# Warm Up

I added a warp-up step that loads rate limit information before accepting requests. The reasoning for this is that, tier information does not change very often, and even
when it changes, it is acceptable to have some delay until changes are propagated. Even if the dataset is large, the information needed for rate limitting is small enough to fit in memory.
At huge scale this must be revisited.

# Cached Rate Limiting Repository

I created a CachedRateLimitingRepository that wraps the existing RateLimitingRepository and adds an in-memory cache using a HashMap wrapped in a RwLock for thread safety.
It is a simple and plain cache strategy where it reads from the cache first, and if not found, it fetches from the database and populates the cache.
In a real-world scenario, this is not needed, as since tier data does nt change often and some delay is usually acceptable, we can have a separate process subscribed to a 
message broker on tier updates or even a polling mechanism to keep the cache updated.

# Writes to the database

In order to avoid writes in the hot path, I delegated writes to the transaction queue table to a background thread subscribed to a channel.
This is totally fine and acceptable, but in real-world scenario, we should consider a message broker instead (or a more event-oriented approach to detect transaction messages
instead of a trigger).

# Multiple instances

To support real scale, independently of performant the service is, we would deploy multiple instances behind some sort of load balancer (API gateway, ingress controller, plan LB, etc),
which can also include traffic managers to route traffic based on clients' regionality. I prepared a very basic but working exampleusing nginx as the lb
(`docker-compose --profile lb up --build -d`)

# Retries and Circuit Breakers

Retries and circuit breakers are not yet implemented. For retries I would use `tokio-retry`, for circuit breaker I would use `tower-circuitbreaker`
(or probably `tower-resilience` as the previous one has been deprecated recently).

In any case, before implementing a circuit breaker, we must stablish points of no return, otherwise we may end up with inconsistencies (e.g. we write to redis but fail
to write in the transaction queue).

# References and more work

https://github.com/flarocca/file_server_challenge
https://github.com/flarocca/TMenos3.Courses.NetCore.DistributedCache
https://github.com/flarocca/tmenos3.netcore.apidemo
https://github.com/flarocca/algorithm_challenges
https://github.com/flarocca/distributed_system_challlenges


