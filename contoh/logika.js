document.getElementById("tombol").addEventListener("click", async () => {
  const hasil = document.getElementById("hasil");
  try {
    const data = await (await fetch("/api/info")).json();
    hasil.textContent = data.nama + " versi " + data.versi;
  } catch {
    hasil.textContent = "Server tidak terhubung.";
  }
});
