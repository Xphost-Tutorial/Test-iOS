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
});
