let main_box;
window.addEventListener("DOMContentLoaded", async () => {
    main_box = document.getElementById("main_box");
    setTimeout(async () => {
      const res2 = await fetch("./api/init_backend", {
        method: "POST",
        headers: { "Content-Type": "text/plain;charset=UTF-8" },
        body: "main.rrs"
        });
        const data = JSON.stringify(await res2.json());
        const div = document.createElement("div");
        div.textContent = data;
        main_box.appendChild(div);
    }, 3000)
});
