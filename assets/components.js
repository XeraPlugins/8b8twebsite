var header = {}; //Empty object to store header data
var footer = {}; //Empty object to store footer data

const defaultMeta = {
    siteName: "8b8t Network",
    siteUrl: "https://www.8b8t.me",
    twitter: "@8b8tme",
    image: "https://www.8b8t.me/assets/img/og-image.png",
    imageAlt: "8b8t Minecraft Server"
};

function getMetaTags(page) {
    const meta = {
        home: {
            title: "8b8t Network - Best Minecraft Server",
            description: "Join 8b8t Network - the ultimate Minecraft experience. Play on survival, creative, and more game modes. Java and Bedrock supported!"
        },
        about: {
            title: "About - 8b8t Network",
            description: "Learn about 8b8t Network - one of the longest running Minecraft servers. Established in 2012, we offer quality gameplay for thousands of players."
        },
        stats: {
            title: "Server Stats - 8b8t Network",
            description: "View real-time player statistics, online counts, and server performance for 8b8t Network Minecraft server."
        },
        commands: {
            title: "Commands - 8b8t Network",
            description: "Browse all available commands on 8b8t Network. Learn how to use chat, economy, spawn, and more."
        },
        vote: {
            title: "Vote - 8b8t Network",
            description: "Vote for 8b8t Network on top Minecraft server lists and earn rewards!"
        },
        terms: {
            title: "Terms of Service - 8b8t Network",
            description: "8b8t Network Terms of Service - read our rules and guidelines for playing on our server."
        },
        privacy: {
            title: "Privacy Policy - 8b8t Network",
            description: "8b8t Network Privacy Policy - understand how we handle and protect your data."
        },
        shop: {
            title: "Shop - 8b8t Network",
            description: "Purchase ranks and perks on 8b8t Network. Support the server and unlock premium features."
        }
    };

    const pageMeta = meta[page] || meta.home;
    const image = pageMeta.image || defaultMeta.image;

    return `
        <meta property="og:site_name" content="${defaultMeta.siteName}">
        <meta property="og:title" content="${pageMeta.title}">
        <meta property="og:description" content="${pageMeta.description}">
        <meta property="og:url" content="${defaultMeta.siteUrl}${window.location.pathname}">
        <meta property="og:image" content="${image}">
        <meta property="og:image:alt" content="${defaultMeta.imageAlt}">
        <meta property="og:type" content="website">
        <meta name="twitter:card" content="summary_large_image">
        <meta name="twitter:title" content="${pageMeta.title}">
        <meta name="twitter:description" content="${pageMeta.description}">
        <meta name="twitter:image" content="${image}">
        <meta name="twitter:site" content="${defaultMeta.twitter}">
        <meta name="twitter:creator" content="${defaultMeta.twitter}">
        <meta name="description" content="${pageMeta.description}">
    `;
}

function setMetaTags(page) {
    const metaTags = getMetaTags(page);
    document.head.insertAdjacentHTML('beforeend', metaTags);
}

// ---- Language (English / Spanish) ----------------------------------------------------------
// Every page loads this file, so switching and the automatic redirect work everywhere, on desktop
// and mobile, for both URL styles the site is served with (/about and /about.html, / and /es/).
const SPANISH_PAGES = ["about", "commands", "index", "lce", "privacy", "stats", "terms", "vote"];

function currentPageLanguage() {
    return window.location.pathname.includes("/es/") ? "es" : "en";
}

function storedLanguage() {
    try {
        return localStorage.getItem("preferredLanguage");
    } catch (error) {
        return null;
    }
}

function storeLanguage(language) {
    try {
        localStorage.setItem("preferredLanguage", language);
    } catch (error) {
        // Storage blocked (private mode): switching still works for the current page.
    }
}

/** This page in the given language, or null if already on it or there is no Spanish version. */
function languagePageUrl(language) {
    const path = window.location.pathname;
    const onSpanishPage = path.includes("/es/");
    const lastPart = path.split("/").pop() || "";
    const pageName = lastPart.replace(/\.html$/, "") || "index";
    const fileName = lastPart === "" ? "" : pageName + (lastPart.endsWith(".html") ? ".html" : "");
    const rest = window.location.search + window.location.hash;

    if (language === "es" && !onSpanishPage && SPANISH_PAGES.includes(pageName)) return "/es/" + fileName + rest;
    if (language === "en" && onSpanishPage) return "/" + fileName + rest;
    return null;
}

// Send returning visitors to their saved language. First-time visitors keep the language of the page
// they arrived on (so following a link to a Spanish page doesn't bounce them to English).
(function applyPreferredLanguage() {
    if (window.location.protocol === "file:") return;
    const preferred = storedLanguage();
    if (preferred !== "en" && preferred !== "es") {
        storeLanguage(currentPageLanguage());
        return;
    }
    const target = languagePageUrl(preferred);
    if (target) window.location.replace(target);
})();

function switchLanguage() {
    const next = currentPageLanguage() === "es" ? "en" : "es";
    storeLanguage(next);
    const target = languagePageUrl(next);
    if (target) window.location.href = target;
    else if (next === "es") window.location.href = "/es/"; // this page has no Spanish version
    else location.reload();
}

// The menu follows the language of the page being shown, so it never mixes with the page content
// (e.g. pages without a Spanish version stay fully English).
switch (window.location.pathname.includes("/es/") ? "es" : "en") {
    case "es":
        header = {
            home: "Inicio",
            chat: "Chat",
            about: "Acerca de",
            stats: "Estadísticas",
            commands: "Comandos",
            track: "Sitio de Seguimiento",
            shop: "Tienda",
            vote: "Votar",
            blog: "Blog",
            terms: "Términos",
            switchLanguage: "Switch Language"
        };
        footer = {
            community: "Comunidad",
            telegram: "Telegram",
            videos: "Videos",
            voteForServer: "Votar por el servidor",
            server: "Servidor",
            blog: "Blog",
            track: "Sitio de Seguimiento",
            status: "Estado del Servidor",
            shop: "Tienda",
            legalSupport: "Legal y Soporte",
            termsOfService: "Términos de servicio",
            privacyPolicy: "Política de privacidad",
            contactUs: "Contáctenos",
            operatedByXERA: "Operado por XERA INC"
        };
        break;

    default:
        header = {
            home: "Home",
            chat: "Chat",
            about: "About",
            stats: "Stats",
            commands: "Commands",
            track: "Track Site",
            shop: "Shop",
            vote: "Vote",
            blog: "Blog",
            terms: "Terms",
            switchLanguage: "Cambiar Idioma"
        };
        footer = {
            community: "Community",
            telegram: "Telegram",
            videos: "Videos",
            voteForServer: "Vote for Server",
            server: "Server",
            blog: "Blog",
            track: "Track Site",
            status: "Server Status",
            shop: "Shop",
            legalSupport: "Legal & Support",
            termsOfService: "Terms of Service",
            privacyPolicy: "Privacy Policy",
            contactUs: "Contact Us",
            operatedByXERA: "Operated by XERA INC"
        };
        break;
}
const headerHTML = `
    <!-- <div class="maintenance-banner" role="status">
        8b8t is back online and updated to 26.2! Illegal Items/Dupe Event ends on August 12! Join 8b8t.me now!
    </div> -->
    <nav class="site-nav">
        <div class="nav-container">
            <a class="nav-logo" href="index.html">
                <picture>
                    <source srcset="https://www.8b8t.me/assets/img/8b8tTrans-1.avif" type="image/avif">
                    <source srcset="https://www.8b8t.me/assets/img/8b8tTrans-1.webp" type="image/webp">
                    <img src="https://www.8b8t.me/assets/img/8b8tTrans-1.png" alt="8b8t">
                </picture>
            </a>

            <ul class="nav-links">
                <li><a href="index.html">${header.home}</a></li>
                <li><a href="about.html">${header.about}</a></li>
                <li><a href="stats.html">${header.stats}</a></li>
                <li><a href="commands.html">${header.commands}</a></li>
                <li><a href="/chat">${header.chat}</a></li>
                <li><a href="https://shop.8b8t.me/category/261032">${header.shop}</a></li>
                 <li><a href="https://www.8b8t.me/vote">${header.vote}</a></li>
                 <li><a href="https://blog.8b8t.me/">${header.blog}</a></li>
                 <li><a href="terms.html">${header.terms}</a></li>
                  
                 <li><button class="language-switcher" onclick="switchLanguage()">${header.switchLanguage}</button></li>
             </ul>
 
             <button class="hamburger" aria-label="Toggle menu">
                <svg class="hamburger-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <line x1="4" y1="6" x2="20" y2="6"></line>
                    <line x1="4" y1="12" x2="20" y2="12"></line>
                    <line x1="4" y1="18" x2="20" y2="18"></line>
                </svg>
                <svg class="close-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <line x1="18" y1="6" x2="6" y2="18"></line>
                    <line x1="6" y1="6" x2="18" y2="18"></line>
                </svg>
            </button>
        </div>

        <div class="mobile-menu">
        
            <ul class="mobile-nav-links">
                <li><a href="index.html">${header.home}</a></li>
                <li><a href="about.html">${header.about}</a></li>
                <li><a href="stats.html">${header.stats}</a></li>
                <li><a href="commands.html">${header.commands}</a></li>
                <li><a href="/chat">${header.chat}</a></li>
                <li><a href="https://shop.8b8t.me/category/261032">${header.shop}</a></li>
                <li><a href="https://www.8b8t.me/vote">${header.vote}</a></li>
                <li><a href="https://blog.8b8t.me/">${header.blog}</a></li>
                <li><a href="terms.html">${header.terms}</a></li>
                <li><button class="language-switcher" onclick="switchLanguage()">${header.switchLanguage}</button></li>
             </ul>
         </div>
     </nav>
`;

const footerHTML = `
    <footer class="site-footer outer">
        <div class="inner">
            <div class="footer-grid">
                <div class="footer-column">
                    <h4>${footer.community}</h4>
                    <ul class="footer-links">
                        <li><a href="https://telegram.8b8t.me">${footer.telegram}</a></li>
                        <li><a href="https://videos.8b8t.me/">${footer.videos}</a></li>
                        <li><a href="https://www.8b8t.me/vote">${footer.voteForServer}</a></li>
                        <li><a href="https://blog.8b8t.me/">${footer.blog}</a></li>
                    </ul>
                </div>

                <div class="footer-column">
                    <h4>${footer.server}</h4>
                    <ul class="footer-links">
                        <li><a href="https://track.8b8t.me/">${footer.track}</a></li>
                        <li><a href="https://status.xera.ca">${footer.status}</a></li>
                        <li><a href="/shop.html">${footer.shop}</a></li>
                     </ul>
                 </div>
 
                 <div class="footer-column">
                     <h4>${footer.legalSupport}</h4>
                    <ul class="footer-links">
                        <li><a href="terms.html">${footer.termsOfService}</a></li>
                        <li><a href="privacy.html">${footer.privacyPolicy}</a></li>
                        <li><a href="mailto:contact@8b8t.me">${footer.contactUs}</a></li>
                    </ul>
                </div>
            </div>

            <div class="footer-bottom">
                <div class="footer-brand">
                    <picture>
                        <source srcset="assets/img/8b8tTrans-1.avif" type="image/avif">
                        <source srcset="assets/img/8b8tTrans-1.webp" type="image/webp">
                        <img class="footer-logo" src="assets/img/8b8tTrans-1.png" alt="8b8t">
                    </picture>
                    <span class="copyright">© 2026 8b8t Network</span>
                </div>

                <div class="social-links">
                    <a href="https://discord.8b8t.me"><i class="fa-brands fa-discord"></i></a>
                    <a href="https://www.youtube.com/@8b8tme"><i class="fa-brands fa-youtube"></i></a>
                    <a href="http://telegram.8b8t.me/"><i class="fa-brands fa-telegram"></i></a>
                    <a href="https://www.reddit.com/r/8b8t/"><i class="fa-brands fa-reddit"></i></a>
                </div>
            </div>

            <div class="gh-powered-by" style="margin-top: 20px; text-align: left;">
                <a href="https://xera.ca" target="_blank">${footer.operatedByXERA}.</a>
            </div>
        </div>
    </footer>
`;

document.addEventListener('DOMContentLoaded', () => {
    const headerElement = document.getElementById('header-placeholder');
    if (headerElement) {
        headerElement.innerHTML = headerHTML;

        // Highlight the current page for both URL styles (/about and /about.html).
        const pageKey = (value) => (value.split('/').pop() || 'index').replace(/\.html$/, '') || 'index';
        const currentPage = pageKey(window.location.pathname);
        const navLinks = headerElement.querySelectorAll('.nav-links a, .mobile-nav-links a');
        navLinks.forEach(link => {
            const href = link.getAttribute('href') || '';
            if (!href.startsWith('http') && pageKey(href) === currentPage) {
                link.classList.add('nav-current');
            }
        });

        const hamburger = headerElement.querySelector('.hamburger');
        const mobileMenu = headerElement.querySelector('.mobile-menu');
        const nav = headerElement.querySelector('.site-nav');

        hamburger.addEventListener('click', () => {
            hamburger.classList.toggle('active');
            mobileMenu.classList.toggle('active');
            nav.classList.toggle('menu-open');
        });

        mobileMenu.querySelectorAll('a').forEach(link => {
            link.addEventListener('click', () => {
                hamburger.classList.remove('active');
                mobileMenu.classList.remove('active');
                nav.classList.remove('menu-open');
            });
        });
    }

    const footerElement = document.getElementById('footer-placeholder');
    if (footerElement) {
        footerElement.innerHTML = footerHTML;
    }
});
