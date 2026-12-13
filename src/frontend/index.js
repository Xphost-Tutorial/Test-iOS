let main_box;
window.addEventListener("DOMContentLoaded", async () => {
	main_box = document.getElementById("main_box");
	setTimeout(async () => {
		const res = await fetch("./api/init_backend", {
			method: "POST",
			headers: { "Content-Type": "text/plain;charset=UTF-8" },
			body: "main.rrs",
		});
		const div = document.createElement("div");
		div.textContent = await res.text();
		main_box.appendChild(div);
	}, 3000);
	setTimeout(async () => {
		const ctrlSignal = new AbortController();
		try {
			let res = await fetch("./api/test_receive_stream", {
				signal: ctrlSignal.signal,
				method: "POST",
				headers: { Accept: "text/event-stream" },
				body: "Hello World!!",
			});
			const div = document.createElement("div");
			main_box.appendChild(div);
			for await (const { _event, data } of sseEvents(res)) {
				div.textContent += data;
			}
		} catch (e) {
			console.log(e);
		}
	}, 5000);
});
