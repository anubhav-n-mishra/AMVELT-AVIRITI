const form = document.querySelector("#navigation");
const address = document.querySelector("#address");
const back = document.querySelector("#back");
const forward = document.querySelector("#forward");

form.addEventListener("submit", (event) => {
    event.preventDefault();
    window.ipc.postMessage("go:" + address.value);
});

for (const name of ["back", "forward", "reload"]) {
    document.querySelector("#" + name).addEventListener("click", () => {
        window.ipc.postMessage(name);
    });
}

address.addEventListener("input", () => address.setCustomValidity(""));

window.updateToolbar = (url, canGoBack, canGoForward) => {
    address.setCustomValidity("");
    address.value = url;
    back.disabled = !canGoBack;
    forward.disabled = !canGoForward;
};

window.invalidAddress = () => {
    address.setCustomValidity("Enter an HTTP or HTTPS web address.");
    address.reportValidity();
};

window.ipc.postMessage("ready");
