# Miniblox-acc-gen

Now rewritten in Rust because the 500 other issues caused by me not writing good code,
and if I did rewrite it in TS, I'd probably copy 50% of the current account gen into this one.

## Docker usage

> [!WARNING]
> Usage in docker is *VERY* EXPERIMENTAL...
> Please report bugs
> and help me fix issues that I don't care about
> because I don't run this on servers!!!

- Run the `Dockerfile` first to build everything,
 you will need to re-do this for updates or modifications
 to the source code.
- then use:
  - `docker compose up generator` to start the generator
  - `docker compose up api` to start the API server
- Note that you will need to terminate the run because for some reason
  docker doesn't send CTRL + C signals when pressing the stop button???

## Progress

- [x] CrazyGames account creator
  - [x] 1:1 GraphQL replica (well, for what we need)
  - [ ] (Optional) Email verifier (inside a separate thread for performance)
  - [ ] (Optional) temp mail API wrapper (required for verification)
    (not doing this, Miniblox doesn't care about it AND I don't need it)

- [x] Miniblox account creator (depends on CrazyGames account creator)
  - [x] A different thread for generating CrazyGames accounts as it goes,
        since vector limited reuse to around 5 tokens.
  - [x] Handlers

- [x] API Server (depends on all accounts creators)
- [x] Account Generator (depends on all accounts creators)
- [x] Proxies (Miniblox's rate limiting feels like 10 seconds, which is annoying)
