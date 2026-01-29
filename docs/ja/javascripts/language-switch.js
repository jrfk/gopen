// Dynamic language switcher for relative paths
// Default language: English
// Alternate language: Japanese (/ja/)
document.addEventListener('DOMContentLoaded', function() {
  const languageLinks = document.querySelectorAll('.md-select__link');

  function getBasePrefix() {
    const enLink = document.querySelector('.md-select__link[hreflang="en"]');
    if (!enLink) {
      return '';
    }
    const href = enLink.getAttribute('href');
    if (!href) {
      return '';
    }
    try {
      const pathname = new URL(href, window.location.origin).pathname;
      return pathname === '/' ? '' : pathname.replace(/\/$/, '');
    } catch (_err) {
      return '';
    }
  }

  languageLinks.forEach(link => {
    link.addEventListener('click', function(e) {
      e.preventDefault();

      const targetLang = this.getAttribute('hreflang');
      const currentPath = window.location.pathname;
      const basePrefix = getBasePrefix();
      const jaPrefix = basePrefix + '/ja';

      let newPath;

      if (targetLang === 'en') {
        // Switch to English (default)
        if (currentPath === jaPrefix || currentPath === jaPrefix + '/') {
          newPath = basePrefix ? basePrefix + '/' : '/';
        } else if (currentPath.startsWith(jaPrefix + '/')) {
          newPath = currentPath.replace(jaPrefix, basePrefix);
        } else {
          return;
        }
      } else if (targetLang === 'ja') {
        // Switch to Japanese
        if (currentPath.startsWith(jaPrefix + '/')) {
          return;
        } else if (currentPath === basePrefix || currentPath === basePrefix + '/') {
          newPath = jaPrefix + '/';
        } else if (basePrefix && currentPath.startsWith(basePrefix + '/')) {
          newPath = jaPrefix + currentPath.slice(basePrefix.length);
        } else if (!basePrefix && currentPath === '/') {
          newPath = '/ja/';
        } else if (!basePrefix) {
          newPath = '/ja' + currentPath;
        } else {
          newPath = jaPrefix + '/';
        }
      }

      if (newPath) {
        window.location.href = newPath;
      }
    });
  });
});
