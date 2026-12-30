# ride.bosatek.com

My snowboarding game. Plain WebGL2 and no libraries; the mountain, physics and camera are written in Rust and built to `ride.wasm`.

Open `index.html` through any web server and it runs. To change the engine, run `engine/build.sh` (needs Rust with the `wasm32-unknown-unknown` target), and `cargo test --release` in `engine/`.

- `engine/`: terrain, physics, tricks, scoring and camera.
- `engine.js` loads it, `draw.js` draws it, `land.js` draws the open mountain, `sound.js` makes the sounds, `game.js` does menus and controls.
- `rides.js`: everything you can ride, its stats and the level that opens it. `music.js`: the songs.
- `engine/src/drift.rs`: the snow. A board or ski is a flat thing held at an angle; its low edge cuts deepest, so flat riding leaves a wide path and a real carve leaves one thin line.
- `stamp.py`: run it before every push, so browsers load the new files instead of the ones they kept.
- `campaign.js`: missions. `gear.js`: what the rider can wear, how the wardrobe is laid out, and the ready-made looks. `ghost.js`: your best run, replayed.
- `gl.js`, `house/`, `img/`, `board.mesh`, `board.webp`: shared with [portfolio.bosatek.com](https://portfolio.bosatek.com/).
