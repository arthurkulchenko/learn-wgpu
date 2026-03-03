build:
	RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web

dev:
	fswatch -o -r ./src | xargs -I {} sh -c "./dev_watch.sh"

serve:
	static-web-server --port 3000 --root .
