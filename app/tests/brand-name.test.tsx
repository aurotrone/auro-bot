import { afterAll, afterEach, beforeAll, expect, test } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { cleanup, render } from "@testing-library/react";
import { BrandName, Trademarked } from "@/components/edition/brand-name";

/**
 * AuroBot's brand marks carry the trademark sign the way open.bot sets it: a small superscript the
 * screen reader skips, so the name is read once and plainly. Any other name stays as it is.
 */

beforeAll(() => GlobalRegistrator.register({ url: "http://localhost/" }));
afterEach(cleanup);
afterAll(async () => {
  await GlobalRegistrator.unregister();
});

function drawLink(name: string) {
  return render(
    <a href="/">
      <BrandName>{name}</BrandName>
    </a>,
  );
}

test.each(["AuroBot", "AuroBot for Business"])(
  "%s is drawn with a superscript trademark sign that is not read aloud",
  (name) => {
    const view = drawLink(name);
    const link = view.getByRole("link", { name });
    expect(link.textContent).toBe(`${name}™`);
    const sign = link.querySelector("sup");
    expect(sign?.textContent).toBe("™");
    expect(sign?.getAttribute("aria-hidden")).toBe("true");
  },
);

test.each(["Acme Assistant", "AuroBot is ready", "Bots"])(
  "%s is drawn as it is, with no trademark sign",
  (name) => {
    const view = drawLink(name);
    const link = view.getByRole("link", { name });
    expect(link.textContent).toBe(name);
    expect(link.querySelector("sup")).toBeNull();
  },
);

/*
 * Where AuroBot is marked in running words (AuroBot Cloud's sign-in screen and the AuroBot for
 * Business dialog), the sign follows each AuroBot, in prose as in names, and is never read aloud.
 */
test.each([
  ["AuroBot for Business", "AuroBot™ for Business"],
  ["Self-hosted AuroBot", "Self-hosted AuroBot™"],
  ["Go to your company's AuroBot", "Go to your company's AuroBot™"],
  [
    "That's AuroBot Cloud. Sign in above.",
    "That's AuroBot™ Cloud. Sign in above.",
  ],
  ["AuroBot and AuroBot Desktop", "AuroBot™ and AuroBot™ Desktop"],
])("%s is drawn as %s, read as it is written", (words, drawn) => {
  const view = render(
    <a href="/">
      <Trademarked>{words}</Trademarked>
    </a>,
  );
  const link = view.getByRole("link", { name: words });
  expect(link.textContent).toBe(drawn);
  for (const sign of link.querySelectorAll("sup"))
    expect(sign.getAttribute("aria-hidden")).toBe("true");
});

test("words without AuroBot are drawn as they are", () => {
  const view = render(
    <a href="/">
      <Trademarked>Book a demo</Trademarked>
    </a>,
  );
  const link = view.getByRole("link", { name: "Book a demo" });
  expect(link.innerHTML).toBe("Book a demo");
});
