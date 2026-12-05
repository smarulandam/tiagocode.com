import { test, expect } from "@playwright/test";

test(
  "article listing hydrates without a terminal navigation mismatch",
  async ({ page }) => {
  const hydrationErrors: string[] = [];
  page.on("pageerror", (error) => {
    if (/hydration|unrecoverable/i.test(error.message)) {
      hydrationErrors.push(error.message);
    }
  });
  page.on("console", (message) => {
    if (
      message.type() === "error" &&
      /hydration|unrecoverable/i.test(message.text())
    ) {
      hydrationErrors.push(message.text());
    }
  });

  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });

  await expect(
    page.getByRole("navigation", { name: "Primary navigation" }),
  ).toBeVisible();
  expect(hydrationErrors).toEqual([]);
  },
);

test("article table of contents hydrates without marker mismatches", async ({ page }) => {
  const hydrationErrors: string[] = [];
  page.on("pageerror", (error) => {
    if (/hydration|unrecoverable/i.test(error.message)) {
      hydrationErrors.push(error.message);
    }
  });
  page.on("console", (message) => {
    if (message.type() === "error" && /hydration|unrecoverable/i.test(message.text())) {
      hydrationErrors.push(message.text());
    }
  });

  await page.goto(
    "http://localhost:3000/articles/split-keyboards/build-guide-split-keyboard-ergodash-rev12#step-8",
    { waitUntil: "networkidle" },
  );
  const tocItems = page
    .locator("nav[aria-label='Article table of contents']")
    .first()
    .locator("[data-article-table-of-contents-index]");
  await expect(tocItems.first()).toBeVisible();
  await expect(tocItems.nth(0).locator("[aria-hidden='true']")).toHaveClass(/hidden/);
  await expect(tocItems.nth(3).locator("[aria-hidden='true']")).not.toHaveClass(/hidden/);
  await expect(tocItems.nth(3).locator("[aria-hidden='true']")).toHaveText("↳");
  expect(hydrationErrors).toEqual([]);
});

test("article media sliders hydrate without marker mismatches", async ({ page }) => {
  const hydrationErrors: string[] = [];
  page.on("pageerror", (error) => {
    if (/hydration|unrecoverable/i.test(error.message)) {
      hydrationErrors.push(error.message);
    }
  });
  page.on("console", (message) => {
    if (message.type() === "error" && /hydration|unrecoverable/i.test(message.text())) {
      hydrationErrors.push(message.text());
    }
  });

  await page.goto(
    "http://localhost:3000/articles/ai/detailed-guide-run-openclaw-raspberry-pi-4",
    { waitUntil: "networkidle" },
  );

  await expect(page.locator("[data-slider-counter]").first()).toHaveText("01 / 10");
  expect(hydrationErrors).toEqual([]);
});

test("Prism plugins stay error-free after returning from an article", async ({ page }) => {
  const prismErrors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error" && /Prism\.plugins|prism-toolbar|prism-copy-to-clipboard/i.test(message.text())) {
      prismErrors.push(message.text());
    }
  });
  page.on("pageerror", (error) => {
    if (/Prism\.plugins|prism-toolbar|prism-copy-to-clipboard/i.test(error.message)) {
      prismErrors.push(error.message);
    }
  });

  await page.goto(
    "http://localhost:3000/articles/ai/detailed-guide-run-openclaw-raspberry-pi-4",
    { waitUntil: "networkidle" },
  );
  await expect(page.locator("[data-slider-counter]").first()).toHaveText("01 / 10", { timeout: 20000 });
  await page.getByRole("link", { name: "./blog" }).click();
  await expect(page).toHaveURL("http://localhost:3000/articles");
  await page.getByRole("link", { name: "./home" }).click();
  await expect(page).toHaveURL("http://localhost:3000/");
  await expect(page.locator("main")).toBeVisible();

  expect(prismErrors).toEqual([]);
});

test("the design footer is shared across homepage and article pages", async ({ page }) => {
  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
  const articleHref = await page
    .locator("section[aria-label='Articles list'] article h2 a")
    .first()
    .getAttribute("href");
  expect(articleHref).not.toBeNull();

  for (const path of ["/", "/articles", articleHref!]) {
    await page.goto(new URL(path, "http://localhost:3000").toString(), {
      waitUntil: "networkidle",
    });

    const footer = page.locator("footer");
    await expect(footer).toHaveCount(1);
    await expect(footer).toHaveCSS("background-color", "rgb(253, 246, 227)");
    await expect(footer).toContainText("Made with love by Santiago Marulanda");
    await expect(
      footer.getByRole("navigation", { name: "Footer navigation" }),
    ).toBeVisible();
    await expect(footer.locator("nav a").first()).toBeVisible();

  }
});

test("the global footer stays at the end on tall short-content pages", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 2040 });

  for (const path of ["/", "/articles"]) {
    await page.goto(`http://localhost:3000${path}`, { waitUntil: "networkidle" });
    const footer = await page.locator("footer").boundingBox();
    expect(footer).not.toBeNull();
    expect(Math.round(footer!.y + footer!.height)).toBeGreaterThanOrEqual(2039);
  }
});

test("category filters update without reloading the page", async ({ page }) => {
  const documentRequests: string[] = [];
  page.on("request", (request) => {
    if (request.resourceType() === "document") documentRequests.push(request.url());
  });

  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
  await expect(page.locator("section[aria-label='Articles list'] article")).toHaveCount(3);

  await Promise.all([
    page.waitForURL(/\/articles\/operating-systems$/),
    page
      .getByRole("group", { name: "Filter articles by category" })
      .getByRole("link", { name: /Operating systems/ })
      .click(),
  ]);

  await expect(page.locator("section[aria-label='Articles list'] article")).toHaveCount(1);
  const activeCategory = page
    .getByRole("group", { name: "Filter articles by category" })
    .getByRole("link", { name: /Operating systems/ });
  const activePill = activeCategory.locator("..");
  await expect(activeCategory).toBeVisible();
  await expect(activePill).toHaveCSS("background-color", "rgb(209, 250, 229)");
  await expect(activePill).toHaveCSS("color", "rgb(11, 93, 86)");
  expect(documentRequests).toHaveLength(1);
});

test("article listing follows the terminal directory design", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });

  await expect(
    page.getByRole("navigation", { name: "Primary navigation" }),
  ).toBeVisible();
  const navBounds = await page.locator("nav[aria-label='Primary navigation'] > div > a").boundingBox();
  const headerBounds = await page.locator("section[aria-label='Articles header and categories']").boundingBox();
  const listBounds = await page.locator("section[aria-label='Articles list']").boundingBox();
  expect(navBounds).not.toBeNull();
  expect(headerBounds).not.toBeNull();
  expect(listBounds).not.toBeNull();
  expect(Math.round(navBounds!.x)).toBe(88);
  expect(Math.round(headerBounds!.width)).toBe(1104);
  expect(Math.abs(navBounds!.x - headerBounds!.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(navBounds!.x - listBounds!.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(headerBounds!.width - listBounds!.width)).toBeLessThanOrEqual(1);
  await expect(page.getByRole("heading", { name: "Blog" })).toBeVisible();
  const allArticleCount = await page.locator("section[aria-label='Articles list'] article").count();
  expect(allArticleCount).toBeGreaterThan(0);
  await expect(page.locator("section[aria-label='Articles list'] article").first()).toBeVisible();
  await expect(
    page.getByRole("group", { name: "Filter articles by category" }),
  ).toBeVisible();

  await Promise.all([
    page.waitForURL(/\/articles\/operating-systems$/),
    page
      .getByRole("group", { name: "Filter articles by category" })
      .getByRole("link", { name: /Operating systems/ })
      .click(),
  ]);
  await expect(page.locator("section[aria-label='Articles list'] article")).toHaveCount(1);
  const filteredArticleCount = await page.locator("section[aria-label='Articles list'] article").count();
  expect(filteredArticleCount).toBeGreaterThan(0);
  expect(filteredArticleCount).toBeLessThan(allArticleCount);
  await expect(page.locator("section[aria-label='Articles list'] article").first()).toBeVisible();
});

test("redesigned pages keep body text at 16px and interface text at least 12px", async ({ page }) => {
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });
    await expect(page.locator("#home-title + p")).toHaveCSS("font-size", "16px");
    await expect(page.locator("nav[aria-label='Site sections'] a").first())
      .toHaveCSS("font-size", "12px");

    await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
    await expect(page.locator("section[aria-label='Articles header and categories'] > div p").nth(1))
      .toHaveCSS("font-size", "16px");
    await expect(page.locator("section[aria-label='Articles list'] article p").first())
      .toHaveCSS("font-size", "16px");
    await expect(page.locator("section[aria-label='Articles list'] article .tabular-nums").first())
      .toHaveCSS("font-size", "12px");
  }
});

test("homepage and article listing use a 72rem desktop content width", async ({ page }) => {
  for (const width of [1280, 1600]) {
    await page.setViewportSize({ width, height: 900 });
    const expectedLeft = width === 1280 ? 88 : 248;

    await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });
    const home = await page.evaluate(() => ({
      brandLeft: document.querySelector("nav[aria-label='Primary navigation'] > div > a")!.getBoundingClientRect().x,
      panelLeft: document.querySelector("#about")!.getBoundingClientRect().x,
      panelWidth: document.querySelector("#about")!.getBoundingClientRect().width,
    }));
    expect(Math.round(home.brandLeft)).toBe(expectedLeft);
    expect(Math.round(home.panelLeft)).toBe(expectedLeft);
    expect(Math.round(home.panelWidth)).toBe(1104);

    await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
    const articles = await page.evaluate(() => ({
      brandLeft: document.querySelector("nav[aria-label='Primary navigation'] > div > a")!.getBoundingClientRect().x,
      panelLeft: document.querySelector("section[aria-label='Articles header and categories']")!.getBoundingClientRect().x,
      panelWidth: document.querySelector("section[aria-label='Articles header and categories']")!.getBoundingClientRect().width,
    }));
    expect(Math.round(articles.brandLeft)).toBe(expectedLeft);
    expect(Math.round(articles.panelLeft)).toBe(expectedLeft);
    expect(Math.round(articles.panelWidth)).toBe(1104);
  }
});

test("homepage background fills a tall desktop viewport", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 2040 });
  await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });

  await expect(page.locator("footer")).toHaveCSS(
    "background-color",
    "rgb(253, 246, 227)",
  );
  const footer = await page.locator("footer").boundingBox();
  expect(footer).not.toBeNull();
  expect(Math.round(footer!.y + footer!.height)).toBeGreaterThanOrEqual(2039);
});

test("terminal navigation uses the page path without an active link", async ({ page }) => {
  for (const [path, pagePath] of [["/", "~"], ["/articles", "~/articles"]] as const) {
    await page.goto(`http://localhost:3000${path}`, { waitUntil: "networkidle" });
    await expect(page.getByRole("navigation", { name: "Site sections" }).getByRole("link", { name: /resume/i })).toHaveCount(0);
    await expect(page.locator("nav[aria-label='Primary navigation'] > div > a span").last()).toHaveText(pagePath);
    await expect(page.locator("[aria-label='Site sections'] a[aria-current='page']")).toHaveCount(0);
  }
});

test("homepage and article spacing follows the mobile reference", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });

  const homeSpacing = await page.evaluate(() => {
    const box = (selector: string) =>
      document.querySelector(selector)!.getBoundingClientRect();
    return {
      navLeft: Math.round(box("nav[aria-label='Primary navigation'] > div > a").x),
      aboutLeft: Math.round(box("#about").x),
      avatarWidth: Math.round(document.querySelector("#about img")!.parentElement!.getBoundingClientRect().width),
      articlePadding: getComputedStyle(boxElement("#blog a")).padding,
      articleImage: Math.round(box("#blog img").width),
      articleImageHeight: Math.round(box("#blog img").height),
    };

    function boxElement(selector: string) {
      return document.querySelector(selector)!;
    }
  });

  expect(homeSpacing.navLeft).toBe(16);
  expect(homeSpacing.aboutLeft).toBe(16);
  expect(homeSpacing.avatarWidth).toBe(56);
  expect(homeSpacing.articlePadding).toBe("14px");
  expect(homeSpacing.articleImage).toBe(96);
  expect(homeSpacing.articleImageHeight).toBe(64);

  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
  const articleSpacing = await page.evaluate(() => {
    const box = (selector: string) =>
      document.querySelector(selector)!.getBoundingClientRect();
    const style = (selector: string) =>
      getComputedStyle(document.querySelector(selector)!);
    return {
      navLeft: Math.round(box("nav[aria-label='Primary navigation'] > div > a").x),
      headerLeft: Math.round(box("section[aria-label='Articles header and categories']").x),
      headerPadding: style("section[aria-label='Articles header and categories']").padding,
      rowPadding: style("section[aria-label='Articles list'] article").padding,
      rowGap: style("section[aria-label='Articles list'] article").columnGap,
      imageWidth: Math.round(document.querySelector("section[aria-label='Articles list'] article img")!.parentElement!.parentElement!.getBoundingClientRect().width),
      imageHeight: Math.round(document.querySelector("section[aria-label='Articles list'] article img")!.parentElement!.parentElement!.getBoundingClientRect().height),
    };
  });

  expect(articleSpacing.navLeft).toBe(16);
  expect(articleSpacing.headerLeft).toBe(16);
  expect(articleSpacing.headerPadding).toBe("14px");
  expect(articleSpacing.rowPadding).toBe("14px");
  expect(articleSpacing.rowGap).toBe("12px");
  expect(articleSpacing.imageWidth).toBe(96);
  expect(articleSpacing.imageHeight).toBe(64);
});

test("website smoke flow covers portfolio, articles list, and article detail", async ({
  page,
}) => {
  await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });
  await expect(
    page.getByRole("navigation", { name: "Primary navigation" }),
  ).toBeVisible();
  await expect(
    page.getByRole("heading", {
      name: "Santiago Marulanda — Software Developer",
    }),
  ).toBeVisible();
  await expect(page.locator("footer")).toContainText(
    "Made with love by Santiago Marulanda",
  );

  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });
  await expect(page.getByText("My Tech Articles")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Blog" })).toBeVisible();

  const firstArticleLink = page.locator("section[aria-label='Articles list'] article h2 a").first();
  await expect(firstArticleLink).toBeVisible();

  const articlePath = await firstArticleLink.getAttribute("href");
  expect(articlePath).toBeTruthy();

  await page.goto(`http://localhost:3000${articlePath!}`, { waitUntil: "networkidle" });
  await expect(page.locator(".article-shell")).toBeVisible();
});

test("article detail follows the terminal design from both article listings", async ({ page }) => {
  for (const listingPath of ["/articles", "/es/articulos"] as const) {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`http://localhost:3000${listingPath}`, { waitUntil: "networkidle" });
    const articleHref = await page
      .locator("section[aria-label='Articles list'] article h2 a")
      .first()
      .getAttribute("href");
    expect(articleHref).toBeTruthy();
    const detailLanguage = articleHref!.startsWith("/es/") ? "es" : "en";

    await page.goto(`http://localhost:3000${articleHref!}`, { waitUntil: "networkidle" });
    await expect(page.locator(".article-shell")).toBeVisible();
    await expect(page.locator("article > header h1")).toBeVisible();
    await expect(page.locator("article > figure img")).toBeVisible();
    const desktopColumns = await page.evaluate(() => {
      const article = document.querySelector(".article-shell .grid > article")!.getBoundingClientRect();
      const toc = document.querySelector(".article-shell .grid > div > aside")!.getBoundingClientRect();
      const shell = document.querySelector(".article-shell")!.getBoundingClientRect();
      const navBrand = document.querySelector("nav[aria-label='Primary navigation'] > div > a")!.getBoundingClientRect();
      const navActions = document.querySelector("nav[aria-label='Primary navigation'] > div > div")!.getBoundingClientRect();
      return {
        articleRight: article.right,
        tocLeft: toc.left,
        tocWidth: toc.width,
        shellLeft: shell.left,
        shellRight: shell.right,
        navLeft: navBrand.left,
        navRight: navActions.right,
      };
    });
    expect(desktopColumns.tocWidth).toBeGreaterThan(0);
    expect(desktopColumns.tocLeft).toBeGreaterThanOrEqual(desktopColumns.articleRight);
    expect(Math.abs(desktopColumns.shellLeft - desktopColumns.navLeft)).toBeLessThanOrEqual(1);
    expect(Math.abs(desktopColumns.shellRight - desktopColumns.navRight)).toBeLessThanOrEqual(1);
    const tableOfContentsStyles = await page.locator(".article-shell .grid > div > aside > div").evaluate((panel) => {
      const style = getComputedStyle(panel);
      const header = panel.querySelector("[data-article-toc-header]")!;
      const firstLink = panel.querySelector("nav a")!;
      return {
        backgroundColor: style.backgroundColor,
        padding: style.padding,
        headerBorderBottomWidth: getComputedStyle(header).borderBottomWidth,
        linkFontSize: getComputedStyle(firstLink).fontSize,
        linkPadding: getComputedStyle(firstLink).padding,
      };
    });
    const tocMarkerAlignment = await page
      .locator(".article-shell .grid > div > aside nav a")
      .evaluateAll((anchors) =>
        anchors.flatMap((anchor) => {
          const marker = anchor.querySelector("[aria-hidden='true']");
          const label = anchor.querySelector(".article-table-of-contents-label");
          if (!marker || !label) return [];
          return [
            Math.abs(
              marker.getBoundingClientRect().top - label.getBoundingClientRect().top,
            ),
          ];
        }),
      );
    expect(tocMarkerAlignment.length).toBeGreaterThan(0);
    expect(Math.max(...tocMarkerAlignment)).toBeLessThanOrEqual(1);
    expect(tableOfContentsStyles.backgroundColor).toBe("rgb(245, 235, 208)");
    expect(tableOfContentsStyles.padding).toBe("20px");
    expect(tableOfContentsStyles.headerBorderBottomWidth).toBe("1px");
    expect(tableOfContentsStyles.linkFontSize).toBe("12px");
    expect(tableOfContentsStyles.linkPadding).toBe("4px 8px 4px 20px");
    const gallery = page.locator("[data-slider]").first();
    if (await gallery.count()) {
      await expect(gallery.locator("[data-slider-header]")).toBeVisible();
      await expect(gallery.locator("[data-slider-counter]")).toHaveText(/^\d{2} \/ \d{2}$/);
      await expect(gallery.locator("[data-slider-prev]")).toBeVisible();
      await expect(gallery.locator("[data-slider-next]")).toBeVisible();
      const slideCount = await gallery.locator(".article-slider-main .splide__slide").count();
      expect(await gallery.locator("[data-slider-dot]").count()).toBe(slideCount);
      expect(await gallery.locator(".article-slider-thumbnails .splide__slide").count()).toBeGreaterThan(0);
      if (slideCount > 1) {
        await gallery.locator("[data-slider-dot]").nth(1).click();
        await expect(gallery.locator("[data-slider-counter]")).toHaveText(`02 / ${String(slideCount).padStart(2, "0")}`);
      }
    }
    const coverSrc = await page.locator("article > figure img").getAttribute("src");
    const duplicatedCoverCount = await page
      .locator("[data-article-content] img")
      .evaluateAll((images, src) => images.filter((image) => image.getAttribute("src") === src).length, coverSrc);
    expect(duplicatedCoverCount).toBe(0);
    await expect(page.getByText(detailLanguage === "es" ? /lectura: ~/ : /reading_time: ~/)).toBeVisible();
    await expect(page.locator("footer")).toBeVisible();

    await page.setViewportSize({ width: 390, height: 844 });
    const dimensions = await page.evaluate(() => ({
      viewport: document.documentElement.clientWidth,
      page: document.documentElement.scrollWidth,
    }));
    expect(dimensions.page).toBeLessThanOrEqual(dimensions.viewport);

    const sectionsButton = page.getByRole("button", { name: /sections/i });
    if (await sectionsButton.isVisible()) {
      await sectionsButton.click();
      await expect(page.locator("[data-article-table-of-contents-sheet='true']")).toBeVisible();
      await expect(page.getByRole("navigation", { name: "Article table of contents" }).last()).toBeVisible();
    }
  }
});

test("language switcher redirects to spanish home from english routes on desktop", async ({
  page,
}) => {
  await page.goto("http://localhost:3000/articles", { waitUntil: "networkidle" });

  const languageTrigger = page.getByRole("button", { name: "Change language" });
  await expect(languageTrigger).toBeVisible();

  await languageTrigger.click();
  await expect(page.getByRole("menu", { name: "Language options" })).toBeVisible();
  await expect(page.locator('[data-language-option="en"]')).toBeVisible();
  await expect(page.locator('[data-language-option="es"]')).toBeVisible();

  await Promise.all([
    page.waitForURL(/\/es$/),
    page.locator('[data-language-option="es"]').click(),
  ]);
});

test("language switcher stays visible on mobile and redirects to english home", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://localhost:3000/es/articulos", { waitUntil: "networkidle" });

  const languageTrigger = page.getByRole("button", { name: "Change language" });
  await expect(languageTrigger).toBeVisible();

  await languageTrigger.click();
  await expect(page.getByRole("menu", { name: "Language options" })).toBeVisible();

  await languageTrigger.focus();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu", { name: "Language options" })).toBeHidden();

  await languageTrigger.click();

  await Promise.all([
    page.waitForURL("http://localhost:3000/"),
    page.locator('[data-language-option="en"]').click(),
  ]);
});

test("logo preserves spanish home when browsing spanish routes", async ({ page }) => {
  await page.goto("http://localhost:3000/es/articulos", { waitUntil: "networkidle" });

  await Promise.all([
    page.waitForURL("http://localhost:3000/es"),
    page.locator("nav[aria-label='Primary navigation'] > div > a").click(),
  ]);
});

test("homepage terminal navigation hydrates without marker mismatches", async ({ page }) => {
  const hydrationErrors: string[] = [];
  const clientAssetStatuses: number[] = [];
  page.on("response", (response) => {
    if (/\/pkg\/website.*\.(js|wasm)$/.test(new URL(response.url()).pathname)) {
      clientAssetStatuses.push(response.status());
    }
  });
  page.on("pageerror", (error) => {
    if (/hydration|unrecoverable/i.test(error.message)) hydrationErrors.push(error.message);
  });
  page.on("console", (message) => {
    if (message.type() === "error" && /hydration|unrecoverable/i.test(message.text())) {
      hydrationErrors.push(message.text());
    }
  });

  await page.goto("http://localhost:3000/", { waitUntil: "networkidle" });
  await expect(page.getByRole("navigation", { name: "Primary navigation" })).toBeVisible();
  expect(clientAssetStatuses).toHaveLength(2);
  expect(clientAssetStatuses.every((status) => status === 200)).toBe(true);
  expect(hydrationErrors).toEqual([]);
});
