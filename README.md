# ride.bosatek.com

My snowboarding game. Plain WebGL2 and no libraries; the mountain, physics and camera are written in Rust and built to `ride.wasm`.

Open `index.html` through any web server and it runs. To change the engine, run `engine/build.sh` (needs Rust with the `wasm32-unknown-unknown` target), and `cargo test --release` in `engine/`.

- `engine/`: terrain, physics, tricks, scoring and camera.
- `engine.js` loads it, `draw.js` draws it, `land.js` draws the open mountain, `sound.js` makes the sounds, `game.js` does menus and controls.
- `campaign.js`: missions. `gear.js`: what the rider can wear. `ghost.js`: your best run, replayed.
- `gl.js`, `house/`, `img/`, `board.mesh`, `board.webp`: shared with [portfolio.bosatek.com](https://portfolio.bosatek.com/).
