# ber

simple rust based tui for ai inference
not trying to be the next claude code or opencode

## current features
- chat with any model from openrouter
- interactive model selector
- show basic model info

## Setup
- clone the repo:
  - ```git clone git@github.com:1xxalexx1/ber.git```
- run the single rust file
  - ```cd ber && cargo run```
- set your api key in the config
  - ```nvim ~/.config/ber/config.toml``` (if you dont use nvim then thats just kinda your fault)
  - here you can also set your default model

## Notes
- for now this app has only been tested on MacOS, it will likely work on linux due to the similarities between them but i do not guarantee it
- it is extremely basic right now, thats the point, no noise, just talk to the ai, test it, be done
- it should be possible to change the provider by just changing the get and post requests tho this is unsupported and untested

## Future
- from scratch agent built in rust
- comparison tool for different provider
- more providers
- ui/ux improvments
- vim-style controls
- a non tui frontend (gpui mayhaps?)
- an ios app
