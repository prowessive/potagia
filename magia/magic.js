const wandButton = document.querySelector("[data-wand]");
const magicStage = document.querySelector("[data-magic-stage]");
const magicStatus = document.querySelector("[data-magic-status]");

if (wandButton && magicStage && magicStatus) {
  wandButton.addEventListener("click", () => {
    const rabbitAppeared = magicStage.classList.toggle("is-revealed");

    wandButton.setAttribute("aria-pressed", String(rabbitAppeared));
    magicStatus.textContent = rabbitAppeared
      ? "A rabbit has appeared from the hat!"
      : "The rabbit has gone back into the hat.";
  });
}