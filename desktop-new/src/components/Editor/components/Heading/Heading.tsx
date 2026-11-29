import styles from "./Heading.module.css";

const { head, name, path } = styles;

export default function Heading({ nameString, pathString }: { nameString: string; pathString: string }) {
  return (
    <header className={head}>
      <div className={path}>{pathString}</div>
      <div className={name}>{nameString}</div>
    </header>
  );
}
