import styles from "./Hero.module.css";

const { header, period, title, tagline } = styles

export default function Hero() {
  return (
    <header className={header}>
      <h1 className={title}>ken</h1>
      <p className={tagline}>The text editor is back<span className={period}>.</span></p>
    </header>
  );
}