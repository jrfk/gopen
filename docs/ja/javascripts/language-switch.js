// Dynamic language switcher for relative paths
// Default language: English (/)
// Alternate language: Japanese (/ja/)
document.addEventListener('DOMContentLoaded', function() {
  const languageLinks = document.querySelectorAll('.md-select__link');

  languageLinks.forEach(link => {
    link.addEventListener('click', function(e) {
      e.preventDefault();

      const targetLang = this.getAttribute('hreflang');
      const currentPath = window.location.pathname;

      let newPath;

      if (targetLang === 'en') {
        // Switch to English (default)
        if (!currentPath.startsWith('/ja/')) {
          // Already in English
          return;
        } else {
          // Remove /ja prefix
          newPath = currentPath.replace('/ja', '') || '/';
        }
      } else if (targetLang === 'ja') {
        // Switch to Japanese
        if (currentPath.startsWith('/ja/')) {
          // Already in Japanese
          return;
        } else if (currentPath === '/') {
          newPath = '/ja/';
        } else {
          // Add /ja prefix
          newPath = '/ja' + currentPath;
        }
      }

      // Navigate to the new path
      window.location.href = newPath;
    });
  });
});
