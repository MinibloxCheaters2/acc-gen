# Miniblox-acc-gen

Now rewritten in Rust because the 500 other issues caused by me not writing good code,
and if I did rewrite it in TS, I'd probably copy 50% of the current account gen into this one.

## Progress

- [ ] CrazyGames account creator
  - [x] 1:1 GraphQL replica (well, for what we need)
  - [ ] (Optional) Email verifier (inside a separate thread for performance)
  - [ ] (Optional) temp mail API wrapper (required for verification)
- [ ] Miniblox account creator (depends on CrazyGames account creator)
  - [ ] A different thread for generating CrazyGames accounts as it goes,
        since vector limited reuse to around 5 tokens.
  - [ ] Handlers

- [ ] API Server (depends on all accounts creators)
- [ ] Account Generator (depends on all accounts creators)
- [ ] Proxies (optional, since only Miniblox has rate limiting, or CrazyGames has some, but it's not noticeable)
