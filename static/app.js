// Offline support: register the service worker, check for a newer one on every
// page so an upgrade's files replace the saved ones, and say when we're offline.
if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js").then((r) => r.update()).catch(() => {});
}
function showOffline() {
  document.body.classList.toggle("offline", !navigator.onLine);
}
addEventListener("online", showOffline);
addEventListener("offline", showOffline);
showOffline();
