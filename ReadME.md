# Miniblox-acc-gen

Now rewritten in Rust because the 500 other issues caused by me not writing good code,
and if I did rewrite it in TS, I'd probably copy 50% of the current account gen into this one.

## Progress

- [x] CrazyGames account creator
  - [x] 1:1 GraphQL replica (well, for what we need)
  - [ ] (Optional) Email verifier (inside a separate thread for performance)
  - [ ] (Optional) temp mail API wrapper (required for verification)
    (not doing this, cloudflare is annoying)
- [x] Miniblox account creator (depends on CrazyGames account creator)
  - [ ] A different thread for generating CrazyGames accounts as it goes,
        since vector limited reuse to around 5 tokens.
  - [ ] Handlers

- [x] API Server (depends on all accounts creators)
- [x] Account Generator (depends on all accounts creators)
- [x] Proxies (Miniblox's rate limiting feels like 10 seconds, which is annoying)
