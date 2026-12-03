import { expect, test } from '@playwright/test';

import { layoutFor } from '../../public/js/world/camera.js';

const ISLAND_PAGES = ['/de-DE/basecamp', '/de-DE/projects', '/de-DE/about', '/de-DE/experience', '/de-DE/contact'];

function collectErrors(page) {
    const errors = [];
    page.on('pageerror', (err) => errors.push(err.message));
    page.on('console', (msg) => { if (msg.type() === 'error') errors.push(msg.text()); });
    return errors;
}

async function openWorld(page, path) {
    await page.goto(path);
    await expect(page.locator('html')).toHaveClass(/world-ready/, { timeout: 60_000 });
    await expect(page.locator('[data-loading]')).toBeHidden({ timeout: 60_000 });
    await page.evaluate(() => { window.__sameDocument = true; });
}

async function expectSameDocument(page) {
    expect(await page.evaluate(() => window.__sameDocument)).toBe(true);
}

test('overview renders the archipelago without errors', async ({ page }) => {
    const errors = collectErrors(page);
    await openWorld(page, '/de-DE');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Niklas');
    await expect(page.locator('[data-pin="projects"]')).toBeVisible();
    expect(errors).toEqual([]);
});

test('dock, project modal and Escape navigate in place', async ({ page }) => {
    const errors = collectErrors(page);
    await openWorld(page, '/de-DE');
    await page.locator('.dock a[data-island="projects"]').click();
    await expect(page).toHaveURL(/\/de-DE\/projects$/);
    await expect(page.locator('#panel-title')).toHaveText('Ausgewählte Arbeit');

    await page.locator('.projects a.project').first().click();
    await expect(page).toHaveURL(/\/de-DE\/projects\/[\w-]+$/);
    await expect(page.locator('[data-modal] #modal-title')).toBeVisible();

    await page.keyboard.press('Escape');
    await expect(page.locator('[data-modal]')).toHaveCount(0);
    await expect(page).toHaveURL(/\/de-DE\/projects$/);

    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(/\/de-DE$/);
    await expect(page.locator('[data-panel]')).toHaveCount(0);
    await expectSameDocument(page);
    expect(errors).toEqual([]);
});

test('browser history restores the previous island', async ({ page }) => {
    await openWorld(page, '/de-DE/about');
    await page.locator('.dock a[data-island="experience"]').click();
    await expect(page).toHaveURL(/\/experience$/);
    await page.goBack();
    await expect(page).toHaveURL(/\/about$/);
    await expect(page.locator('[data-panel="about"]')).toBeVisible();
    await expectSameDocument(page);
});

test('contact form reports a delivery failure when mail is not configured', async ({ page }) => {
    await openWorld(page, '/de-DE/contact');
    await page.locator('#name').fill('Ada Lovelace');
    await page.locator('#email').fill('ada@example.com');
    await page.locator('#subject').fill('Projektanfrage');
    await page.locator('#message').fill('Hallo Niklas, ich habe ein Projekt im Kopf.');
    const response = page.waitForResponse('**/api/contact');
    await page.locator('[data-contact-submit]').click();
    expect((await response).status()).toBe(503);
    await expect(page.locator('[data-contact-error]')).toBeVisible();
});

test('island pages never overflow sideways', async ({ page }) => {
    for (const path of ISLAND_PAGES) {
        await page.goto(path);
        const overflow = await page.evaluate(() => ['body', '#panel-scroll'].map((sel) => {
            const el = document.querySelector(sel);
            return el.scrollWidth - el.clientWidth;
        }));
        expect(Math.max(...overflow), path).toBeLessThanOrEqual(0);
    }
});

test('the panel collapses on narrow screens only', async ({ page }) => {
    await openWorld(page, '/de-DE/about');
    const toggle = page.locator('[data-panel-toggle]');
    const { width, height } = page.viewportSize();
    if (layoutFor(width, height) !== 'narrow') {
        await expect(toggle).toBeHidden();
        return;
    }
    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await expect(page.locator('#panel-scroll')).toBeHidden();
    await toggle.click();
    await expect(page.locator('#panel-scroll')).toBeVisible();
});

test('short landscape screens put the dock beside the panel', async ({ page }) => {
    const { width, height } = page.viewportSize();
    test.skip(layoutFor(width, height) !== 'short', 'short landscape layout only');
    await openWorld(page, '/de-DE/about');
    const dock = await page.locator('.dock').boundingBox();
    const panel = await page.locator('[data-panel]').boundingBox();
    expect(dock.height).toBeGreaterThan(dock.width);
    expect(panel.x).toBeGreaterThan(dock.x + dock.width);
    expect(panel.y + panel.height).toBeLessThanOrEqual(height);
});

test('very low landscape screens keep the dock and legal links on screen', async ({ page }) => {
    const { width, height } = page.viewportSize();
    test.skip(layoutFor(width, height) !== 'short', 'short landscape layout only');
    await page.setViewportSize({ width: 640, height: 280 });
    await openWorld(page, '/de-DE');
    const brand = await page.locator('.brand').boundingBox();
    const dock = await page.locator('.dock').boundingBox();
    expect(dock.y).toBeGreaterThanOrEqual(brand.y + brand.height);
    expect(dock.y + dock.height).toBeLessThanOrEqual(280);
    await expect(page.locator('.intro-foot a')).toHaveCount(2);
    for (const link of await page.locator('.intro-foot a').all()) {
        const box = await link.boundingBox();
        expect(box.y + box.height).toBeLessThanOrEqual(280);
    }
    const foot = await page.locator('.intro-foot').boundingBox();
    expect(foot.y + foot.height).toBeLessThanOrEqual(280);
});

test('the availability line shows where it leaves the legal links free', async ({ page }) => {
    const { width, height } = page.viewportSize();
    test.skip(layoutFor(width, height) !== 'short', 'one run covers the fixed viewports');
    await openWorld(page, '/de-DE');
    for (const [w, h, shown] of [
        [703, 340, false],
        [704, 340, true],
        [703, 341, true],
        [320, 431, false],
        [320, 451, true],
        [350, 446, false],
        [599, 450, false],
        [600, 450, true],
        [599, 451, true],
        [750, 340, true],
        [1093, 520, true],
        [1440, 505, true],
        [1440, 540, true],
        [1440, 541, true],
    ]) {
        const size = `${w}x${h}`;
        await page.setViewportSize({ width: w, height: h });
        const line = page.locator('.intro .tag-accent');
        await expect(line, size).toBeVisible({ visible: shown });
        await expect(page.locator('.intro-hint'), size).toBeVisible({ visible: w > 860 && h > 540 });
        const dock = await page.locator('.dock').boundingBox();
        const foot = await page.locator('.intro-foot').boundingBox();
        const limit = layoutFor(w, h) === 'short' ? h : dock.y;
        expect(foot.y + foot.height, size).toBeLessThanOrEqual(limit);
        if (shown) {
            const box = await line.boundingBox();
            expect(box.y + box.height, size).toBeLessThanOrEqual(foot.y);
        }
    }
});

test.describe('when the OS asks for less motion', () => {
    test.use({ reducedMotion: 'reduce' });

    test('nothing gets switched off', async ({ page }) => {
        await openWorld(page, '/de-DE');
        const world = page.locator('#world');
        const shot = () => world.screenshot({ animations: 'disabled', scale: 'css' });
        // The canvas keeps settling briefly after load, so one differing pair proves nothing.
        let previous = await shot();
        for (let i = 0; i < 4; i++) {
            await page.waitForTimeout(500);
            const current = await shot();
            expect(current.equals(previous), `frame ${i + 1} equals the one before`).toBe(false);
            previous = current;
        }
        const duration = await page.locator('.lang a').first().evaluate((el) => getComputedStyle(el).transitionDuration);
        expect(duration).not.toMatch(/^0s(, 0s)*$/);
        expect(await page.locator('.pin-dot').first().evaluate((el) => getComputedStyle(el).animationName)).toBe('pulse');

        await page.evaluate(() => {
            window.__panelEntered = false;
            new MutationObserver((records) => {
                if (records.some((r) => r.target.classList?.contains('is-entering'))) window.__panelEntered = true;
            }).observe(document.querySelector('main'), { subtree: true, attributes: true, attributeFilter: ['class'] });
        });
        await page.locator('.dock a[data-island="about"]').click();
        await expect(page.locator('[data-panel]')).toBeVisible();
        expect(await page.evaluate(() => window.__panelEntered)).toBe(true);
    });
});

test.describe('without JavaScript', () => {
    test.use({ javaScriptEnabled: false });

    test('pages stay readable and navigable', async ({ page }) => {
        await page.goto('/de-DE/about');
        await expect(page.locator('#panel-title')).toHaveText('Niklas Tat');
        await expect(page.locator('.pins')).toBeHidden();
        await page.locator('.dock a[data-island="contact"]').click();
        await expect(page).toHaveURL(/\/de-DE\/contact$/);
        await expect(page.locator('[data-contact-form]')).toBeVisible();
    });
});
