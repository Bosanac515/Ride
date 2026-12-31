# ride.bosatek.com

My snowboarding game. Plain WebGL2 and no libraries; the mountain, physics and camera are written in Rust and built to `ride.wasm`.

Open `index.html` through any web server and it runs. To change the engine, run `engine/build.sh` (needs Rust with the `wasm32-unknown-unknown` target), and `cargo test --release` in `engine/`.

- `engine/`: terrain, physics, tricks, scoring and camera.
- `engine.js` loads it, `draw.js` draws it, `land.js` draws the open mountain, `game.js` does menus and controls.
- `rides.js`: everything you can ride, its stats and the level that opens it. `music.js`: the songs.
- `sound.js`, `samples.js`: every sound is worked out in the browser, on a worker, right after the first click. No audio files.
- `shop.js`, `engine/src/shop.rs`: the Board Room. The walk in, the camera and the stand are in the engine; the shelves and cards are on the page.
- `lesson.js`: the tutorial, one step at a time. `engine/src/rivals.rs`: the riders you race, their balance, bumps and shoves.
- `engine/src/drift.rs`: the snow. A board or ski is a flat thing held at an angle; its low edge cuts deepest, so flat riding leaves a wide path and a real carve leaves one thin line.
- `stamp.py`: run it before every push, so browsers load the new files instead of the ones they kept.
- `campaign.js`: missions. `gear.js`: what the rider can wear, how the wardrobe is laid out, and the ready-made looks. `ghost.js`: your best run, replayed.
- `gl.js`, `house/`, `img/`, `board.mesh`, `board.webp`: shared with [portfolio.bosatek.com](https://portfolio.bosatek.com/).

## Recordings

Everything you hear is made by the game itself except the people cheering. Those are two recordings from freesound.org, both released under CC0 (free for any use):

- `cheer-small.mp3`: "Crowd.Yay.Applause.25ppl.Long.wav" by jessepash, https://freesound.org/people/jessepash/sounds/139973/
- `cheer-big.mp3`: "RoaringCrowd.wav" by benfree, https://freesound.org/people/benfree/sounds/130568/
