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

## Riding with friends

Each game runs on its own computer and tells the others in the room where its rider is. The server (`worker/worker.js`, a Cloudflare Worker) checks the keys, passes those lines on and keeps count. It only runs where the site is served by that Worker (`wrangler.jsonc`); on a plain static host the Friends button never shows and everything else works as before. `online.js` is the game's side of it, `voice.js` is the proximity voice.

To put it online:

1. In the Cloudflare dashboard, create a Worker by importing this repository. `npx wrangler deploy` is the deploy command.
2. Add two secrets to the Worker: `HOST_WORD` (yours, to start rooms) and `SQUAD_WORD` (your friends', to join). Make them different, and never write either one in the repository.
3. Try it at the `workers.dev` address. Once it is right, move `ride.bosatek.com` over: remove the DNS record that points at GitHub Pages and uncomment `routes` in `wrangler.jsonc`.

Three wrong keys block an address. To lift every block, add a secret called `UNBAN` with any new value.

**Daily stop.** On the Workers Free plan nothing is billed; it stops until midnight UTC (on a paid plan, extra use is billed). Ride also counts its own use, warns everyone at 80% of its cap and closes the rooms at 100%. The cap is about half the free allowance, to leave room for other Workers, and it is an estimate. `DAY_REQUESTS` and `DAY_SECONDS` change it.

**Voice** goes straight from computer to computer (WebRTC), so riders who turn it on can see each other's internet address. There is no relay server, so a few strict networks will not connect. The Friends screen lets each rider pick a microphone and test it (four seconds recorded and played back, never sent).

## Recordings

Everything you hear is made by the game itself except the people cheering. Those are two recordings from freesound.org, both released under CC0 (free for any use):

- `cheer-small.mp3`: "Crowd.Yay.Applause.25ppl.Long.wav" by jessepash, https://freesound.org/people/jessepash/sounds/139973/
- `cheer-big.mp3`: "RoaringCrowd.wav" by benfree, https://freesound.org/people/benfree/sounds/130568/
